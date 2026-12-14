mod support;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use polym_core::error::LauncherError;
use polym_core::tools::FeaturesView;
use polym_core::transfer::net::Cidr;
use support::transfer::{NodeOpts, connected, node, offline, test_config, until};

fn port_open(addr: std::net::SocketAddr) -> bool {
    TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok()
}

#[tokio::test(flavor = "multi_thread")]
async fn listens_only_when_switched_on_and_connected() {
    let mut n = node(NodeOpts { receive: false, ..Default::default() });
    let v = until(&mut n.view, "view", |v| v.supported).await;
    assert!(!v.receiving);
    assert!(v.invite, "lời mời bật hiện khi nhận file đang tắt");
    assert!(n.handle.local_addr().is_none());

    n.handle.set_receiving(true).await.unwrap();
    let addr = n.handle.local_addr().expect("đang nghe");
    assert_eq!(addr.ip().to_string(), "127.0.0.1");
    assert!(port_open(addr));
    let v = until(&mut n.view, "receiving", |v| v.receiving).await;
    assert!(!v.invite);
    assert_eq!(*n.directory.presence.lock().unwrap(), vec![true]);
    assert_eq!(*n.notify.receiving.lock().unwrap(), vec![true]);

    n.net.send_replace(offline());
    until(&mut n.view, "stopped", |v| !v.receiving).await;
    assert!(n.handle.local_addr().is_none());
    assert!(!port_open(addr), "mất kết nối thì đóng cổng");
    assert_eq!(*n.directory.presence.lock().unwrap(), vec![true, false]);

    n.net.send_replace(connected("127.0.0.2"));
    until(&mut n.view, "rebound", |v| v.receiving).await;
    assert_eq!(n.handle.local_addr().unwrap().ip().to_string(), "127.0.0.2", "IP đổi thì nghe ở IP mới");

    n.handle.set_receiving(false).await.unwrap();
    assert!(n.handle.local_addr().is_none());
    assert_eq!(n.directory.presence.lock().unwrap().last(), Some(&false));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_feature_flag_closes_the_receiver() {
    let mut n = node(NodeOpts::default());
    until(&mut n.view, "receiving", |v| v.receiving).await;
    n.features.set(FeaturesView { send_file: false, ..FeaturesView::ALL_ON });
    until(&mut n.view, "stopped", |v| !v.receiving).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn unsupported_platform_never_listens() {
    let mut cfg = test_config();
    cfg.supported = false;
    let mut n = node(NodeOpts { config: cfg, ..Default::default() });
    let v = until(&mut n.view, "view", |_| true).await;
    assert!(!v.supported && !v.invite);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(n.handle.local_addr().is_none());
    assert!(n.directory.presence.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn presence_repeats_while_receiving() {
    let mut cfg = test_config();
    cfg.presence_every = Duration::from_millis(200);
    let mut n = node(NodeOpts { config: cfg, ..Default::default() });
    until(&mut n.view, "receiving", |v| v.receiving).await;
    tokio::time::sleep(Duration::from_millis(900)).await;
    let sent = n.directory.presence.lock().unwrap().clone();
    assert!(sent.len() >= 3 && sent.iter().all(|&b| b), "{sent:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_busy_port_keeps_receiving_off() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut cfg = test_config();
    cfg.port = taken.local_addr().unwrap().port();
    let mut n = node(NodeOpts { config: cfg, receive: false, ..Default::default() });
    until(&mut n.view, "view", |v| v.supported).await;
    assert_eq!(n.handle.set_receiving(true).await, Err(LauncherError::P2pPortBusy));
    let v = until(&mut n.view, "off", |v| !v.receiving).await;
    assert!(v.invite, "vẫn tắt nên lời mời còn");
    assert!(n.directory.presence.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn sources_outside_the_range_are_cut_before_http() {
    let mut cfg = test_config();
    cfg.range = Cidr::parse("100.64.0.0/10").unwrap();
    let mut n = node(NodeOpts { config: cfg, ..Default::default() });
    until(&mut n.view, "receiving", |v| v.receiving).await;
    let addr = n.handle.local_addr().unwrap();

    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let body = r#"{"files":[{"name":"a.txt","size":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#;
    let req = format!(
        "POST /v1/offer HTTP/1.1\r\nhost: x\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    let _ = s.write_all(req.as_bytes());
    let mut buf = Vec::new();
    let n_read = s.read_to_end(&mut buf).unwrap_or(0);
    assert_eq!(n_read, 0, "không trả lời gì: {}", String::from_utf8_lossy(&buf));
    assert!(n.notify.offers.lock().unwrap().is_empty());
    assert_eq!(n.directory.peer_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
}

mod inbox {
    use std::time::Duration;

    use polym_core::drives::DriveState;
    use polym_core::error::LauncherError;
    use polym_core::transfer::{State, UserEntry};

    use super::support::transfer::{NodeOpts, eventually, node, peer, share, test_config, until};

    fn user(id: &str, name: &str) -> UserEntry {
        UserEntry { user_id: id.into(), name: name.into(), email: format!("{id}@cty.vn") }
    }

    fn src(n: &super::support::transfer::Node, name: &str, data: &[u8]) -> std::path::PathBuf {
        let p = n.tmp.path().join("src").join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, data).unwrap();
        p
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn mail_goes_from_one_user_to_another_through_the_share() {
        let shared = tempfile::tempdir().unwrap();
        let mut a = node(NodeOpts {
            receive: false,
            share: Some(shared.path().to_path_buf()),
            me: ("u-an", "An"),
            ..Default::default()
        });
        *a.directory.users.lock().unwrap() = vec![user("u-binh", "Bình")];
        *a.directory.peers.lock().unwrap() = vec![peer("pc", "Chi", "127.0.0.3")];
        let dir = a.handle.directory().await.unwrap();
        assert!(dir.share_ready);
        assert_eq!(dir.others.iter().map(|u| u.user_id.as_str()).collect::<Vec<_>>(), vec!["u-binh"]);

        let id = a
            .handle
            .send_inbox("u-binh", vec![src(&a, "a.txt", b"aaa"), src(&a, "b.txt", b"bb")])
            .await
            .unwrap();
        let v =
            until(&mut a.view, "sent", |v| v.active.iter().any(|t| t.id == id && t.state.is_final())).await;
        let t = v.active.iter().find(|t| t.id == id).unwrap();
        assert_eq!(t.state, State::Done);
        assert_eq!(t.user_name, "Bình");

        let mut b = node(NodeOpts {
            share: Some(shared.path().to_path_buf()),
            me: ("u-binh", "Bình"),
            ..Default::default()
        });
        let v = until(&mut b.view, "mail", |v| !v.inbox.by_sender.is_empty()).await;
        let s = &v.inbox.by_sender[0];
        assert_eq!((s.name.as_str(), s.files, s.bytes), ("An", 2, 5));
        eventually("toast", || !b.notify.inbox.lock().unwrap().is_empty()).await;

        let id = b.handle.inbox_save(s.batches.clone()).await.unwrap();
        let v =
            until(&mut b.view, "saved", |v| v.active.iter().any(|t| t.id == id && t.state.is_final())).await;
        assert_eq!(v.active.iter().find(|t| t.id == id).unwrap().state, State::Done);
        assert_eq!(std::fs::read(b.root.join("An").join("a.txt")).unwrap(), b"aaa");
        until(&mut b.view, "empty", |v| v.inbox.by_sender.is_empty()).await;
        assert_eq!(b.notify.inbox.lock().unwrap().len(), 1, "chỉ báo một lần");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_mailbox_waits_for_the_share_drive() {
        let mut a = node(NodeOpts { share_ready: false, ..Default::default() });
        until(&mut a.view, "view", |v| v.supported).await;
        assert!(!a.handle.directory().await.unwrap().share_ready);
        assert_eq!(
            a.handle.send_inbox("u-binh", vec![a.tmp.path().join("x")]).await,
            Err(LauncherError::InboxNotReady)
        );
        a.drives.send_replace(share(DriveState::Connected));
        eventually("share ready", || futures_ready(&a)).await;
    }

    fn futures_ready(a: &super::support::transfer::Node) -> bool {
        let h = a.handle.clone();
        std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(async { h.directory().await.map(|d| d.share_ready).unwrap_or(false) })
        })
        .join()
        .unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn skip_hides_until_next_run_and_rescans_pick_up_new_mail() {
        let shared = tempfile::tempdir().unwrap();
        let mut cfg = test_config();
        cfg.inbox_every = Duration::from_millis(300);
        let mut b = node(NodeOpts {
            config: cfg,
            share: Some(shared.path().to_path_buf()),
            me: ("u-binh", "Bình"),
            ..Default::default()
        });
        until(&mut b.view, "view", |v| v.supported).await;
        let a = node(NodeOpts {
            receive: false,
            share: Some(shared.path().to_path_buf()),
            me: ("u-an", "An"),
            ..Default::default()
        });
        a.handle.send_inbox("u-binh", vec![src(&a, "a.txt", b"a")]).await.unwrap();
        let v = until(&mut b.view, "mail", |v| !v.inbox.by_sender.is_empty()).await;
        assert!(!v.inbox.hidden);
        b.handle.inbox_skip();
        let v = until(&mut b.view, "hidden", |v| v.inbox.hidden).await;
        assert_eq!(v.inbox.by_sender[0].files, 1, "bỏ qua vẫn giữ file");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unreachable_send_can_go_to_the_mailbox_instead() {
    use polym_core::transfer::State;
    let shared = tempfile::tempdir().unwrap();
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut cfg = test_config();
    cfg.peer_port = closed;
    let mut a = node(NodeOpts {
        config: cfg,
        receive: false,
        share: Some(shared.path().to_path_buf()),
        ..Default::default()
    });
    *a.directory.peers.lock().unwrap() = vec![support::transfer::peer("pb", "Bình", "127.0.0.1")];
    let p = a.tmp.path().join("a.txt");
    std::fs::write(&p, "a").unwrap();
    let id = a.handle.send("pb", vec![p]).await.unwrap();
    until(&mut a.view, "failed", |v| {
        v.active.iter().any(|t| t.id == id && t.error == Some(LauncherError::P2pUnreachable))
    })
    .await;
    let new = a.handle.to_inbox(&id).await.unwrap();
    let v = until(&mut a.view, "inbox", |v| v.active.iter().any(|t| t.id == new && t.state.is_final())).await;
    assert_eq!(v.active.iter().find(|t| t.id == new).unwrap().state, State::Done);
    assert!(v.active.iter().all(|t| t.id != id), "thẻ gửi trực tiếp đã đóng");
    assert_eq!(polym_core::transfer::inbox::list(shared.path(), "u-pb").unwrap().len(), 1);
}

mod settings {
    use std::time::Duration;

    use polym_core::transfer::State;

    use super::support::transfer::{NodeOpts, node, peer, until};

    #[tokio::test(flavor = "multi_thread")]
    async fn invite_shows_until_dismissed_or_switched_on() {
        let mut n = node(NodeOpts { receive: false, ..Default::default() });
        assert!(until(&mut n.view, "view", |v| v.supported).await.invite);
        n.handle.dismiss_invite();
        until(&mut n.view, "dismissed", |v| !v.invite).await;
        assert!(n.settings.dismissed.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_new_folder_applies_to_new_transfers_only() {
        let mut b = node(NodeOpts::default());
        *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
        until(&mut b.view, "receiving", |v| v.receiving).await;
        let port = b.handle.local_addr().unwrap().port();
        let mut cfg = super::support::transfer::test_config();
        cfg.peer_port = port;
        let mut a = node(NodeOpts { config: cfg, receive: false, ..Default::default() });
        *a.directory.peers.lock().unwrap() = vec![peer("pb", "Bình", "127.0.0.1")];
        let src = a.tmp.path().join("a.txt");
        std::fs::write(&src, "a").unwrap();

        let other = b.tmp.path().join("Nhan");
        b.handle.set_receive_dir(Some(other.clone()));
        let v = until(&mut b.view, "dir", |v| v.receive_dir == other).await;
        assert_eq!(v.receive_dir, other);

        let h = b.handle.clone();
        let mut bv = b.view.clone();
        tokio::spawn(async move {
            let o = until(&mut bv, "offer", |v| !v.offers.is_empty()).await;
            h.answer(o.offers[0].id, true);
        });
        let id = a.handle.send("pb", vec![src]).await.unwrap();
        until(&mut a.view, "done", |v| v.active.iter().any(|t| t.id == id && t.state == State::Done)).await;
        assert!(other.join("An").join("a.txt").exists());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn switching_off_mid_transfer_lets_it_finish() {
        let mut b = node(NodeOpts::default());
        *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
        until(&mut b.view, "receiving", |v| v.receiving).await;
        let base = format!("http://{}/v1", b.handle.local_addr().unwrap());
        let h = b.handle.clone();
        let mut bv = b.view.clone();
        tokio::spawn(async move {
            let o = until(&mut bv, "offer", |v| !v.offers.is_empty()).await;
            h.answer(o.offers[0].id, true);
        });
        let data = vec![5u8; 512 * 1024];
        let sha = super::support::transfer::sha256_hex(&data);
        let r: serde_json::Value = reqwest::Client::new()
            .post(format!("{base}/offer"))
            .json(&serde_json::json!({"files":[{"name":"x.bin","size":data.len(),"sha256":sha}]}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let id = r["transfer_id"].as_str().unwrap().to_string();

        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Vec<u8>, std::io::Error>>(4);
        let mut rx = rx;
        let body = reqwest::Body::wrap_stream(futures_util::stream::poll_fn(move |cx| rx.poll_recv(cx)));
        let put = tokio::spawn(
            reqwest::Client::new()
                .put(format!("{base}/transfer/{id}/0"))
                .header("content-range", format!("bytes 0-{}/{}", data.len() - 1, data.len()))
                .header("content-length", data.len())
                .body(body)
                .send(),
        );
        tx.send(Ok(data[..1024].to_vec())).await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        b.handle.set_receiving(false).await.unwrap();
        assert!(b.handle.local_addr().is_none(), "không nhận lời mời mới");
        tx.send(Ok(data[1024..].to_vec())).await.unwrap();
        drop(tx);
        assert_eq!(put.await.unwrap().unwrap().status(), 200, "lần đang nhận vẫn xong");
        assert_eq!(b.notify.receiving.lock().unwrap().clone(), vec![true, false]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_stalled_put_cannot_write_after_a_newer_one() {
        let mut b = node(NodeOpts::default());
        *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
        until(&mut b.view, "receiving", |v| v.receiving).await;
        let base = format!("http://{}/v1", b.handle.local_addr().unwrap());
        let h = b.handle.clone();
        let mut bv = b.view.clone();
        tokio::spawn(async move {
            let o = until(&mut bv, "offer", |v| !v.offers.is_empty()).await;
            h.answer(o.offers[0].id, true);
        });
        let data: Vec<u8> = (0..512 * 1024).map(|i| (i % 251) as u8).collect();
        let sha = super::support::transfer::sha256_hex(&data);
        let r: serde_json::Value = reqwest::Client::new()
            .post(format!("{base}/offer"))
            .json(&serde_json::json!({"files":[{"name":"x.bin","size":data.len(),"sha256":sha}]}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let id = r["transfer_id"].as_str().unwrap().to_string();
        let url = format!("{base}/transfer/{id}/0");
        let range = |from: usize| format!("bytes {from}-{}/{}", data.len() - 1, data.len());

        let (tx, mut rx) = tokio::sync::mpsc::channel::<Result<Vec<u8>, std::io::Error>>(4);
        let body = reqwest::Body::wrap_stream(futures_util::stream::poll_fn(move |cx| rx.poll_recv(cx)));
        let stalled = tokio::spawn(
            reqwest::Client::new()
                .put(&url)
                .header("content-range", range(0))
                .header("content-length", data.len())
                .body(body)
                .send(),
        );
        tx.send(Ok(data[..1024].to_vec())).await.unwrap();
        let part = b.root.join(".polym-incoming").join(&id).join("0.part");
        super::support::transfer::eventually("1 KiB in", || {
            std::fs::metadata(&part).is_ok_and(|m| m.len() == 1024)
        })
        .await;

        let fresh = reqwest::Client::new()
            .put(&url)
            .header("content-range", range(1024))
            .body(data[1024..].to_vec())
            .send()
            .await
            .unwrap();
        assert_eq!(fresh.status(), 200);

        // Late data from the old request, with its body still open so the client does not abort it first.
        let _ = tx.send(Ok(vec![0xEE; 4096])).await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(std::fs::read(b.root.join("An").join("x.bin")).unwrap(), data);
        drop(tx);
        let stalled = stalled.await.unwrap().map(|r| r.status().as_u16());
        assert!(!matches!(stalled, Ok(200)), "{stalled:?}");
    }
}
