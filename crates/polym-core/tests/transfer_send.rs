mod support;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use polym_core::error::LauncherError;
use polym_core::transfer::{FileState, State, TransfersView};
use support::transfer::{Node, NodeOpts, node, peer, test_config, until};
use tokio::sync::watch;

// B receives on its own port; A knows B at 127.0.0.1 and dials that port.
async fn pair(b_cfg: polym_core::transfer::worker::TransferConfig) -> (Node, Node) {
    let mut b = node(NodeOpts { config: b_cfg, ..Default::default() });
    *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
    until(&mut b.view, "B receiving", |v| v.receiving).await;
    let port = b.handle.local_addr().unwrap().port();
    let a = sender_to(port);
    (a, b)
}

fn sender_to(port: u16) -> Node {
    let mut cfg = test_config();
    cfg.peer_port = port;
    let a = node(NodeOpts { config: cfg, receive: false, ..Default::default() });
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

fn auto_answer(n: &Node, accept: bool) {
    let mut view = n.view.clone();
    let handle = n.handle.clone();
    tokio::spawn(async move {
        loop {
            let v = until(&mut view, "offer", |v| !v.offers.is_empty()).await;
            for o in v.offers {
                handle.answer(o.id, accept);
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
}

fn record_states(view: &watch::Receiver<TransfersView>) -> Arc<Mutex<Vec<State>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let out = seen.clone();
    let mut view = view.clone();
    tokio::spawn(async move {
        loop {
            if let Some(t) = view.borrow_and_update().active.first() {
                let mut s = out.lock().unwrap();
                if s.last() != Some(&t.state) {
                    s.push(t.state);
                }
            }
            if view.changed().await.is_err() {
                return;
            }
        }
    });
    seen
}

async fn final_state(a: &mut Node) -> polym_core::transfer::TransferView {
    let v = until(&mut a.view, "final", |v| v.active.first().is_some_and(|t| t.state.is_final())).await;
    v.active[0].clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_three_files_end_to_end() {
    let (mut a, b) = pair(test_config()).await;
    auto_answer(&b, true);
    let seen = record_states(&a.view);
    let big = vec![42u8; 3 * 1024 * 1024 + 17];
    let paths = vec![write(&a, "a.txt", b"alpha"), write(&a, "big.bin", &big), write(&a, "empty", b"")];
    a.handle.send("pb", paths).await.unwrap();

    let t = final_state(&mut a).await;
    assert_eq!(t.state, State::Done, "{t:#?}");
    assert_eq!(t.user_name, "Bình");
    assert!(t.files.iter().all(|f| f.state == FileState::Done));
    assert_eq!(t.done, t.total);
    let got = b.root.join("An");
    assert_eq!(std::fs::read(got.join("a.txt")).unwrap(), b"alpha");
    assert_eq!(std::fs::read(got.join("big.bin")).unwrap(), big);
    assert_eq!(std::fs::read(got.join("empty")).unwrap(), b"");

    let seen = seen.lock().unwrap().clone();
    let order = [State::Preparing, State::WaitingAccept, State::Sending, State::Done];
    let mut it = seen.iter();
    for s in order.iter().skip(1) {
        assert!(it.any(|x| x == s), "thiếu {s:?} trong {seen:?}");
    }
    assert!(!a.state_dir.join(format!("{}.json", t.id)).exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn declined_and_unanswered_offers() {
    let mut cfg = test_config();
    cfg.offer_timeout = Duration::from_secs(1);
    let (mut a, b) = pair(cfg).await;
    auto_answer(&b, false);
    a.handle.send("pb", vec![write(&a, "a.txt", b"a")]).await.unwrap();
    let t = final_state(&mut a).await;
    assert_eq!((t.state, t.error), (State::Declined, Some(LauncherError::P2pDeclined)));
    a.handle.dismiss(&t.id);

    let (mut a, _b) = pair({
        let mut c = test_config();
        c.offer_timeout = Duration::from_secs(1);
        c
    })
    .await;
    a.handle.send("pb", vec![write(&a, "a.txt", b"a")]).await.unwrap();
    let t = final_state(&mut a).await;
    assert_eq!((t.state, t.error), (State::TimedOut, Some(LauncherError::P2pTimeout)));
}

#[tokio::test(flavor = "multi_thread")]
async fn old_versions_and_unreachable_machines() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};
    let old = MockServer::start().await;
    Mock::given(any()).respond_with(ResponseTemplate::new(404)).mount(&old).await;
    let mut a = sender_to(old.address().port());
    a.handle.send("pb", vec![write(&a, "a.txt", b"a")]).await.unwrap();
    let t = final_state(&mut a).await;
    assert_eq!(t.error, Some(LauncherError::P2pOldVersion));

    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut a = sender_to(closed);
    a.handle.send("pb", vec![write(&a, "a.txt", b"a")]).await.unwrap();
    let t = final_state(&mut a).await;
    assert_eq!((t.state, t.error), (State::Failed, Some(LauncherError::P2pUnreachable)));

    let a = sender_to(closed);
    assert_eq!(
        a.handle.send("nobody", vec![write(&a, "a.txt", b"a")]).await,
        Err(LauncherError::P2pUnreachable)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unreadable_file_does_not_stop_the_others() {
    let (mut a, b) = pair(test_config()).await;
    auto_answer(&b, true);
    let missing = a.tmp.path().join("src").join("missing.txt");
    a.handle.send("pb", vec![write(&a, "a.txt", b"a"), missing, write(&a, "c.txt", b"c")]).await.unwrap();
    let t = final_state(&mut a).await;
    assert_eq!(t.state, State::Done);
    assert_eq!(t.files[1].state, FileState::Failed);
    assert_eq!(t.files[1].error, Some(LauncherError::P2pFileRead));
    assert_eq!(t.files[0].state, FileState::Done);
    assert_eq!(t.files[2].state, FileState::Done);
    assert!(b.root.join("An").join("c.txt").exists());
    let offered = b.notify.offers.lock().unwrap()[0].files.len();
    assert_eq!(offered, 2, "file không đọc được không nằm trong lời mời");
}

#[tokio::test(flavor = "multi_thread")]
async fn progress_rate_and_eta_while_sending() {
    let (mut a, b) = pair(test_config()).await;
    auto_answer(&b, true);
    let big = vec![1u8; 64 * 1024 * 1024];
    a.handle.send("pb", vec![write(&a, "big.bin", &big)]).await.unwrap();
    let v = until(&mut a.view, "sending progress", |v| {
        v.active
            .first()
            .is_some_and(|t| t.state == State::Sending && t.done > 0 && t.rate > 0 && t.eta.is_some())
            || v.active.first().is_some_and(|t| t.state == State::Done)
    })
    .await;
    let t = &v.active[0];
    assert!(t.state == State::Done || t.files[0].done <= t.files[0].size);
    final_state(&mut a).await;
}
