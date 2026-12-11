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
