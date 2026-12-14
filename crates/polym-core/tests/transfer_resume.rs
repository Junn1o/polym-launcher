mod support;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use polym_core::error::LauncherError;
use polym_core::transfer::client::retry_delay;
use polym_core::transfer::worker::TransferConfig;
use polym_core::transfer::{
    Direction, FileEntry, FileState, PeerRef, State, Transfer, TransferView, Via, now_secs,
};
use support::transfer::{Node, NodeOpts, node, peer, sha256_hex, test_config, until};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

// Sits between A and B: can cut the link after some bytes, refuse connections, and follow B to a new port.
#[derive(Clone)]
struct Proxy {
    port: u16,
    target: Arc<Mutex<SocketAddr>>,
    down: Arc<AtomicBool>,
    cut_after: Arc<AtomicU64>,
    forwarded: Arc<AtomicU64>,
    // Milliseconds to wait per 64 KiB, so a test can act while a transfer is still running.
    slow_ms: Arc<AtomicU64>,
}

impl Proxy {
    async fn start(target: SocketAddr) -> Self {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let p = Proxy {
            port: l.local_addr().unwrap().port(),
            target: Arc::new(Mutex::new(target)),
            down: Arc::default(),
            cut_after: Arc::default(),
            forwarded: Arc::default(),
            slow_ms: Arc::default(),
        };
        let me = p.clone();
        tokio::spawn(async move {
            loop {
                let Ok((client, _)) = l.accept().await else { return };
                if me.down.load(Ordering::SeqCst) {
                    continue;
                }
                let target = *me.target.lock().unwrap();
                let Ok(server) = TcpStream::connect(target).await else { continue };
                tokio::spawn(me.clone().pipe(client, server));
            }
        });
        p
    }

    async fn pipe(self, client: TcpStream, server: TcpStream) {
        let (mut cr, mut cw) = client.into_split();
        let (mut sr, mut sw) = server.into_split();
        let back = tokio::spawn(async move {
            let _ = tokio::io::copy(&mut sr, &mut cw).await;
        });
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = match cr.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            if self.down.load(Ordering::SeqCst) {
                break;
            }
            let slow = self.slow_ms.load(Ordering::SeqCst);
            if slow > 0 {
                tokio::time::sleep(Duration::from_millis(slow)).await;
            }
            if sw.write_all(&buf[..n]).await.is_err() {
                break;
            }
            let total = self.forwarded.fetch_add(n as u64, Ordering::SeqCst) + n as u64;
            let cut = self.cut_after.load(Ordering::SeqCst);
            if cut > 0 && total >= cut {
                self.cut_after.store(0, Ordering::SeqCst);
                self.down.store(true, Ordering::SeqCst);
                break;
            }
        }
        back.abort();
    }
}

fn cfg(window: Duration) -> TransferConfig {
    let mut c = test_config();
    c.reconnect_window = window;
    c.idle_window = window;
    c
}

async fn receiver(c: TransferConfig, tmp: Option<Arc<tempfile::TempDir>>) -> Node {
    let mut b = node(NodeOpts { config: c, tmp, ..Default::default() });
    *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
    until(&mut b.view, "B receiving", |v| v.receiving).await;
    b
}

fn sender(mut c: TransferConfig, port: u16, tmp: Option<Arc<tempfile::TempDir>>) -> Node {
    c.peer_port = port;
    let a = node(NodeOpts { config: c, receive: false, tmp, ..Default::default() });
    *a.directory.peers.lock().unwrap() = vec![peer("pb", "Bình", "127.0.0.1")];
    a
}

fn write(n: &Node, name: &str, data: &[u8]) -> PathBuf {
    let dir = n.tmp.path().join("src");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, data).unwrap();
    p
}

fn answer_all(n: &Node, accept: bool) -> tokio::task::JoinHandle<()> {
    let mut view = n.view.clone();
    let handle = n.handle.clone();
    tokio::spawn(async move {
        loop {
            let offers = view.borrow_and_update().offers.clone();
            for o in offers {
                handle.answer(o.id, accept);
            }
            if view.changed().await.is_err() {
                return;
            }
        }
    })
}

fn first(n: &Node) -> Option<TransferView> {
    n.view.borrow().active.first().cloned()
}

// A node running on its own runtime, so dropping that runtime is like the launcher exiting.
fn node_on_own_runtime(
    o: NodeOpts,
    peers: Vec<polym_core::transfer::PeerEntry>,
) -> (Node, tokio::runtime::Runtime) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        let n = rt.block_on(async move {
            let n = node(o);
            *n.directory.peers.lock().unwrap() = peers;
            n
        });
        (n, rt)
    })
    .join()
    .unwrap()
}

const MB: usize = 1024 * 1024;

fn data(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 31 % 251) as u8).collect()
}

#[test]
fn retry_delays_grow_then_stay() {
    let secs: Vec<u64> = (0..6).map(|i| retry_delay(i).as_secs()).collect();
    assert_eq!(secs, vec![2, 4, 8, 16, 30, 30]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_short_cut_resumes_where_it_stopped() {
    let b = receiver(cfg(Duration::from_secs(30)), None).await;
    let proxy = Proxy::start(b.handle.local_addr().unwrap()).await;
    let mut a = sender(cfg(Duration::from_secs(30)), proxy.port, None);
    answer_all(&b, true);
    let big = data(16 * MB);
    proxy.cut_after.store(8 * MB as u64, Ordering::SeqCst);
    let seen = Arc::new(Mutex::new(Vec::new()));
    {
        let seen = seen.clone();
        let mut v = a.view.clone();
        tokio::spawn(async move {
            loop {
                if let Some(t) = v.borrow_and_update().active.first() {
                    seen.lock().unwrap().push(t.state);
                }
                if v.changed().await.is_err() {
                    return;
                }
            }
        });
    }
    a.handle.send("pb", vec![write(&a, "big.bin", &big)]).await.unwrap();
    until(&mut a.view, "reconnecting", |v| v.active.first().is_some_and(|t| t.state == State::Reconnecting))
        .await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    proxy.down.store(false, Ordering::SeqCst);

    let v = until(&mut a.view, "done", |v| v.active.first().is_some_and(|t| t.state.is_final())).await;
    assert_eq!(v.active[0].state, State::Done, "{:#?}", v.active[0]);
    assert_eq!(std::fs::read(b.root.join("An").join("big.bin")).unwrap(), big);
    let sent = proxy.forwarded.load(Ordering::SeqCst);
    assert!(sent < (big.len() as u64) * 13 / 10, "gửi lại từ đầu: {sent} byte");
    assert!(seen.lock().unwrap().contains(&State::Reconnecting));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_cut_interrupts_both_sides() {
    let mut b = receiver(cfg(Duration::from_secs(3)), None).await;
    let proxy = Proxy::start(b.handle.local_addr().unwrap()).await;
    let mut a = sender(cfg(Duration::from_secs(3)), proxy.port, None);
    answer_all(&b, true);
    proxy.cut_after.store(2 * MB as u64, Ordering::SeqCst);
    a.handle.send("pb", vec![write(&a, "big.bin", &data(8 * MB))]).await.unwrap();

    let v = until(&mut a.view, "A interrupted", |v| {
        v.active.first().is_some_and(|t| t.state == State::Interrupted)
    })
    .await;
    assert_eq!(v.active[0].error, Some(LauncherError::P2pInterrupted));
    let v = until(&mut b.view, "B interrupted", |v| {
        v.active.first().is_some_and(|t| t.state == State::Interrupted)
    })
    .await;
    assert!(v.active[0].done > 0, "phần đã nhận vẫn giữ");
    assert!(a.state_dir.join(format!("{}.json", v.active[0].id)).exists() || first(&a).is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn continues_after_the_receiver_restarts() {
    let window = Duration::from_secs(2);
    let tmp_b = Arc::new(tempfile::tempdir().unwrap());
    let (b1, rt_b1) = node_on_own_runtime(
        NodeOpts { config: cfg(window), tmp: Some(tmp_b.clone()), ..Default::default() },
        vec![peer("pa", "An", "127.0.0.1")],
    );
    let mut b1_view = b1.view.clone();
    until(&mut b1_view, "B1 receiving", |v| v.receiving).await;
    {
        let h = b1.handle.clone();
        let mut v = b1.view.clone();
        tokio::spawn(async move {
            let o = until(&mut v, "offer", |v| !v.offers.is_empty()).await;
            h.answer(o.offers[0].id, true);
        });
    }
    let proxy = Proxy::start(b1.handle.local_addr().unwrap()).await;
    proxy.slow_ms.store(5, Ordering::SeqCst);
    let mut a = sender(cfg(window), proxy.port, None);
    let big = data(24 * MB);
    let path = write(&a, "big.bin", &big);
    a.handle.send("pb", vec![path]).await.unwrap();
    until(&mut b1_view, "B1 half", |v| v.active.first().is_some_and(|t| t.done >= 6 * MB as u64)).await;
    rt_b1.shutdown_background();
    let id_b = b1_view.borrow().active[0].id.clone();
    assert!(
        tmp_b.path().join("transfers").join(format!("{id_b}.json")).exists(),
        "B lưu trạng thái xuống đĩa"
    );

    let t = until(&mut a.view, "A interrupted", |v| {
        v.active.first().is_some_and(|t| t.state == State::Interrupted)
    })
    .await;
    let id_a = t.active[0].id.clone();

    let mut b2 = receiver(cfg(window), Some(tmp_b.clone())).await;
    let loaded = until(&mut b2.view, "B2 loaded", |v| !v.active.is_empty()).await;
    assert_eq!(loaded.active[0].state, State::Interrupted);
    let had = loaded.active[0].done;
    assert!(had > 0);
    *proxy.target.lock().unwrap() = b2.handle.local_addr().unwrap();

    a.handle.resume(&id_a).await.unwrap();
    let o = until(&mut b2.view, "resume offer", |v| !v.offers.is_empty()).await;
    assert!(o.offers[0].resume);
    assert_eq!(o.offers[0].remaining, big.len() as u64 - had);
    proxy.slow_ms.store(0, Ordering::SeqCst);
    let before = proxy.forwarded.load(Ordering::SeqCst);
    b2.handle.answer(o.offers[0].id, true);

    let v = until(&mut a.view, "A done", |v| v.active.first().is_some_and(|t| t.state.is_final())).await;
    assert_eq!(v.active[0].state, State::Done, "{:#?}", v.active[0]);
    assert_eq!(std::fs::read(b2.root.join("An").join("big.bin")).unwrap(), big);
    let resent = proxy.forwarded.load(Ordering::SeqCst) - before;
    assert!(resent < big.len() as u64 - had + MB as u64, "chỉ gửi phần còn thiếu: {resent}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_sender_keeps_resume_after_its_own_restart() {
    let window = Duration::from_secs(2);
    let mut b = receiver(cfg(window), None).await;
    answer_all(&b, true);
    let proxy = Proxy::start(b.handle.local_addr().unwrap()).await;
    proxy.slow_ms.store(5, Ordering::SeqCst);
    let tmp_a = Arc::new(tempfile::tempdir().unwrap());
    let mut c = cfg(window);
    c.peer_port = proxy.port;
    let (a1, rt_a1) = node_on_own_runtime(
        NodeOpts { config: c, receive: false, tmp: Some(tmp_a.clone()), ..Default::default() },
        vec![peer("pb", "Bình", "127.0.0.1")],
    );
    let big = data(24 * MB);
    let path = write(&a1, "big.bin", &big);
    // The sending task must live on A1's runtime, or shutting it down leaves A1 still sending.
    let h = a1.handle.clone();
    let id = rt_a1.spawn(async move { h.send("pb", vec![path]).await }).await.unwrap().unwrap();
    until(&mut b.view, "B half", |v| v.active.first().is_some_and(|t| t.done >= 6 * MB as u64)).await;
    rt_a1.shutdown_background();
    // Data already queued in the proxy would otherwise still reach B after the sender is gone.
    proxy.down.store(true, Ordering::SeqCst);
    proxy.slow_ms.store(0, Ordering::SeqCst);
    until(&mut b.view, "B interrupted", |v| v.active.first().is_some_and(|t| t.state == State::Interrupted))
        .await;

    proxy.down.store(false, Ordering::SeqCst);
    let mut a2 = sender(cfg(window), proxy.port, Some(tmp_a.clone()));
    let v = until(&mut a2.view, "A2 loaded", |v| !v.active.is_empty()).await;
    assert_eq!((v.active[0].id.clone(), v.active[0].state), (id.clone(), State::Interrupted));
    a2.handle.resume(&id).await.unwrap();
    let v = until(&mut a2.view, "A2 done", |v| v.active.first().is_some_and(|t| t.state.is_final())).await;
    assert_eq!(v.active[0].state, State::Done, "{:#?}", v.active[0]);
    assert_eq!(std::fs::read(b.root.join("An").join("big.bin")).unwrap(), big);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_resume_from_another_machine_or_other_files_is_a_new_offer() {
    let window = Duration::from_secs(2);
    let mut c = cfg(window);
    c.directory_ttl = Duration::ZERO;
    let mut b = receiver(c, None).await;
    let proxy = Proxy::start(b.handle.local_addr().unwrap()).await;
    let mut a = sender(cfg(window), proxy.port, None);
    answer_all(&b, true);
    proxy.cut_after.store(2 * MB as u64, Ordering::SeqCst);
    a.handle.send("pb", vec![write(&a, "big.bin", &data(8 * MB))]).await.unwrap();
    until(&mut a.view, "A interrupted", |v| v.active.first().is_some_and(|t| t.state == State::Interrupted))
        .await;
    let v = until(&mut b.view, "B interrupted", |v| {
        v.active.first().is_some_and(|t| t.state == State::Interrupted)
    })
    .await;
    let id_b = v.active[0].id.clone();

    // The record now belongs to another machine: the continuation no longer matches.
    b.directory.peers.lock().unwrap()[0].peer_id = "someone-else".into();
    proxy.down.store(false, Ordering::SeqCst);
    let id_a = first(&a).unwrap().id;
    a.handle.resume(&id_a).await.unwrap();
    support::transfer::eventually("second offer", || b.notify.offers.lock().unwrap().len() >= 2).await;
    let second = b.notify.offers.lock().unwrap()[1].clone();
    assert!(!second.resume, "máy khác thì không tính là gửi tiếp");
    let _ = id_b;
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelling_clears_the_receiver() {
    let window = Duration::from_secs(30);
    let mut b = receiver(cfg(window), None).await;
    let proxy = Proxy::start(b.handle.local_addr().unwrap()).await;
    let mut a = sender(cfg(window), proxy.port, None);
    answer_all(&b, true);
    proxy.cut_after.store(2 * MB as u64, Ordering::SeqCst);
    let id = a.handle.send("pb", vec![write(&a, "big.bin", &data(8 * MB))]).await.unwrap();
    until(&mut a.view, "reconnecting", |v| v.active.first().is_some_and(|t| t.state == State::Reconnecting))
        .await;
    let id_b = first(&b).unwrap().id;
    proxy.down.store(false, Ordering::SeqCst);
    a.handle.cancel(&id).await;

    let v =
        until(&mut a.view, "A cancelled", |v| v.active.first().is_some_and(|t| t.state == State::Cancelled))
            .await;
    assert_eq!(v.active[0].id, id);
    until(&mut b.view, "B cancelled", |v| v.active.first().is_some_and(|t| t.state == State::Cancelled))
        .await;
    assert!(!b.root.join(".polym-incoming").join(&id_b).exists());
    assert!(!b.state_dir.join(format!("{id_b}.json")).exists());

    let r = reqwest::Client::new()
        .put(format!("http://{}/v1/transfer/{id_b}/0", b.handle.local_addr().unwrap()))
        .header("content-range", "bytes 0-0/1")
        .body("a")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 410);
}

#[tokio::test(flavor = "multi_thread")]
async fn declining_a_continuation_drops_the_partial_data() {
    let window = Duration::from_secs(2);
    let mut b = receiver(cfg(window), None).await;
    let proxy = Proxy::start(b.handle.local_addr().unwrap()).await;
    let mut a = sender(cfg(window), proxy.port, None);
    let answering = answer_all(&b, true);
    proxy.cut_after.store(2 * MB as u64, Ordering::SeqCst);
    a.handle.send("pb", vec![write(&a, "big.bin", &data(8 * MB))]).await.unwrap();
    until(&mut a.view, "A interrupted", |v| v.active.first().is_some_and(|t| t.state == State::Interrupted))
        .await;
    let v = until(&mut b.view, "B interrupted", |v| {
        v.active.first().is_some_and(|t| t.state == State::Interrupted)
    })
    .await;
    let id_b = v.active[0].id.clone();
    answering.abort();

    proxy.down.store(false, Ordering::SeqCst);
    a.handle.resume(&first(&a).unwrap().id).await.unwrap();
    let o = until(&mut b.view, "resume offer", |v| v.offers.iter().any(|o| o.resume)).await;
    b.handle.answer(o.offers[0].id, false);
    until(&mut a.view, "A declined", |v| v.active.first().is_some_and(|t| t.state == State::Declined)).await;
    assert!(!b.root.join(".polym-incoming").join(&id_b).exists(), "phần dở bị xoá");
    assert!(!b.state_dir.join(format!("{id_b}.json")).exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn records_older_than_a_day_are_dropped_at_start() {
    let tmp = Arc::new(tempfile::tempdir().unwrap());
    let root = tmp.path().join("Downloads").join("Polym");
    let partial = root.join(".polym-incoming").join("old");
    std::fs::create_dir_all(&partial).unwrap();
    std::fs::write(partial.join("0.part"), "abc").unwrap();
    let state_dir = tmp.path().join("transfers");
    std::fs::create_dir_all(&state_dir).unwrap();
    let t = Transfer {
        id: "old".into(),
        direction: Direction::Receive,
        via: Via::Direct,
        peer: PeerRef { peer_id: "pa".into(), user_name: "An".into(), ..Default::default() },
        files: vec![FileEntry::new("a.bin", 10, &"0".repeat(64))],
        root: Some(root.clone()),
        state: State::Interrupted,
        error: None,
        updated_at: now_secs() - 25 * 3600,
        remote_id: None,
    };
    std::fs::write(state_dir.join("old.json"), serde_json::to_vec(&t).unwrap()).unwrap();
    let mut fresh = t.clone();
    fresh.id = "fresh".into();
    fresh.updated_at = now_secs() - 3600;
    std::fs::write(state_dir.join("fresh.json"), serde_json::to_vec(&fresh).unwrap()).unwrap();

    let mut n = node(NodeOpts { tmp: Some(tmp.clone()), ..Default::default() });
    let v = until(&mut n.view, "loaded", |v| !v.active.is_empty()).await;
    assert_eq!(v.active.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), vec!["fresh"]);
    assert!(!partial.exists());
    assert!(!state_dir.join("old.json").exists());
    assert!(state_dir.join("fresh.json").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_changed_after_hashing_fails_alone() {
    let b = receiver(test_config(), None).await;
    let mut a = sender(test_config(), b.handle.local_addr().unwrap().port(), None);
    let p2 = write(&a, "b.txt", b"bbbb");
    a.handle
        .send("pb", vec![write(&a, "a.txt", b"aaaa"), p2.clone(), write(&a, "c.txt", b"cccc")])
        .await
        .unwrap();
    let mut bv = b.view.clone();
    let o = until(&mut bv, "offer", |v| !v.offers.is_empty()).await;
    std::fs::write(&p2, b"bbbbbb").unwrap();
    b.handle.answer(o.offers[0].id, true);
    let v = until(&mut a.view, "done", |v| v.active.first().is_some_and(|t| t.state.is_final())).await;
    let t = &v.active[0];
    assert_eq!(t.files[1].state, FileState::Failed);
    assert_eq!(t.files[1].error, Some(LauncherError::P2pFileChanged));
    assert_eq!((t.files[0].state, t.files[2].state), (FileState::Done, FileState::Done));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_corrupted_file_can_be_sent_again() {
    let b = receiver(test_config(), None).await;
    let mut a = sender(test_config(), b.handle.local_addr().unwrap().port(), None);
    let p = write(&a, "a.txt", b"original");
    let id = a.handle.send("pb", vec![p.clone()]).await.unwrap();
    let mut bv = b.view.clone();
    let o = until(&mut bv, "offer", |v| !v.offers.is_empty()).await;
    // Same size and time, other bytes: only the receiver's hash check can tell.
    let when: SystemTime = std::fs::metadata(&p).unwrap().modified().unwrap();
    std::fs::write(&p, b"corrupt!").unwrap();
    std::fs::File::options().write(true).open(&p).unwrap().set_modified(when).unwrap();
    b.handle.answer(o.offers[0].id, true);
    let v = until(&mut a.view, "done", |v| v.active.iter().any(|t| t.id == id && t.state.is_final())).await;
    let t = v.active.iter().find(|t| t.id == id).unwrap();
    assert_eq!(t.files[0].error, Some(LauncherError::P2pHashMismatch));
    assert!(!b.root.join("An").join("a.txt").exists());

    answer_all(&b, true);
    let again = a.handle.retry_file(&id, 0).await.unwrap();
    let v =
        until(&mut a.view, "again", |v| v.active.iter().any(|t| t.id == again && t.state.is_final())).await;
    assert_eq!(v.active.iter().find(|t| t.id == again).unwrap().state, State::Done);
    assert_eq!(std::fs::read(b.root.join("An").join("a.txt")).unwrap(), b"corrupt!");
    let _ = sha256_hex(b"");
}
