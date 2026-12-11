mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use polym_core::transfer::{FileState, State};
use serde_json::{Value, json};
use support::transfer::{Node, NodeOpts, node, peer, sha256_hex, test_config, until};

const ZERO: &str = "0000000000000000000000000000000000000000000000000000000000000000";

async fn receiver(o: NodeOpts) -> (Node, String) {
    let mut b = node(o);
    *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
    until(&mut b.view, "receiving", |v| v.receiving).await;
    let base = format!("http://{}/v1", b.handle.local_addr().unwrap());
    (b, base)
}

fn http() -> reqwest::Client {
    reqwest::Client::new()
}

async fn offer(base: &str, body: Value) -> reqwest::Response {
    http().post(format!("{base}/offer")).json(&body).send().await.unwrap()
}

async fn code_of(r: reqwest::Response) -> (u16, String) {
    let s = r.status().as_u16();
    let v: Value = r.json().await.unwrap_or(json!({}));
    (s, v["code"].as_str().unwrap_or_default().to_string())
}

// Answers the next offer that reaches `n` once it shows in the view.
fn answer_next(n: &Node, accept: bool) {
    let mut view = n.view.clone();
    let handle = n.handle.clone();
    tokio::spawn(async move {
        let v = until(&mut view, "offer", |v| !v.offers.is_empty()).await;
        handle.answer(v.offers[0].id, accept);
    });
}

fn file(name: &str, data: &[u8]) -> Value {
    json!({ "name": name, "size": data.len(), "sha256": sha256_hex(data) })
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_offers_are_refused() {
    let (_b, base) = receiver(NodeOpts::default()).await;
    let many: Vec<Value> =
        (0..1001).map(|i| json!({"name": format!("{i}"), "size": 0, "sha256": ZERO})).collect();
    for body in [
        json!({ "files": [] }),
        json!({ "files": many }),
        json!({ "files": [{ "name": "x".repeat(256), "size": 1, "sha256": ZERO }] }),
        json!({ "files": [{ "name": "a", "size": 1, "sha256": "xyz" }] }),
        json!({ "files": [{ "name": "a", "size": 1, "sha256": ZERO.to_uppercase().replace('0', "A") }] }),
        json!({ "files": [{ "name": "", "size": 1, "sha256": ZERO }] }),
        json!({ "nope": 1 }),
    ] {
        assert_eq!(code_of(offer(&base, body).await).await, (400, "BAD_OFFER".into()));
    }
    let huge =
        json!({ "files": [{ "name": "a", "size": 1, "sha256": ZERO }], "pad": "x".repeat(1024 * 1024) });
    assert_eq!(code_of(offer(&base, huge).await).await, (400, "BAD_OFFER".into()));
}

#[tokio::test(flavor = "multi_thread")]
async fn unknown_senders_are_refused_after_one_refresh() {
    let (b, base) = receiver(NodeOpts::default()).await;
    b.directory.peers.lock().unwrap().clear();
    let before = b.directory.peer_calls.load(Ordering::SeqCst);
    assert_eq!(
        code_of(offer(&base, json!({"files":[file("a.txt", b"a")]})).await).await,
        (403, "UNKNOWN_SENDER".into())
    );
    assert!(b.directory.peer_calls.load(Ordering::SeqCst) - before <= 2);
    assert!(b.notify.offers.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn too_many_waiting_offers_is_busy() {
    let mut cfg = test_config();
    cfg.max_offers = 2;
    let (mut b, base) = receiver(NodeOpts { config: cfg, ..Default::default() }).await;
    let body = json!({"files":[file("a.txt", b"a")]});
    let waiting: Vec<_> = (0..2).map(|_| tokio::spawn(offer_owned(base.clone(), body.clone()))).collect();
    until(&mut b.view, "two offers", |v| v.offers.len() == 2).await;
    assert_eq!(code_of(offer(&base, body).await).await, (503, "BUSY".into()));
    for o in b.view.borrow().offers.clone() {
        b.handle.answer(o.id, false);
    }
    for w in waiting {
        assert_eq!(code_of(w.await.unwrap()).await, (403, "DECLINED".into()));
    }
}

async fn offer_owned(base: String, body: Value) -> reqwest::Response {
    offer(&base, body).await
}

#[tokio::test(flavor = "multi_thread")]
async fn not_enough_space_is_refused_before_asking() {
    let (b, base) = receiver(NodeOpts::default()).await;
    b.os.free.store(150 * 1024 * 1024, Ordering::SeqCst);
    let body = json!({"files":[{"name":"big.bin","size": 60u64 * 1024 * 1024, "sha256": ZERO}]});
    assert_eq!(code_of(offer(&base, body).await).await, (507, "NO_SPACE".into()));
    assert!(b.notify.offers.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn declined_and_timed_out_offers() {
    let mut cfg = test_config();
    cfg.offer_timeout = Duration::from_secs(1);
    let (b, base) = receiver(NodeOpts { config: cfg, ..Default::default() }).await;
    let body = json!({"files":[file("a.txt", b"a")], "sender_name": "Giám đốc"});

    answer_next(&b, false);
    assert_eq!(code_of(offer(&base, body.clone()).await).await, (403, "DECLINED".into()));
    let shown = b.notify.offers.lock().unwrap()[0].clone();
    assert_eq!(shown.user_name, "An", "tên lấy từ danh bạ, không lấy tên tự khai");
    assert_eq!(shown.peer_name, "may-pa");
    assert_eq!(shown.files.len(), 1);
    assert_eq!(shown.total, 1);

    assert_eq!(code_of(offer(&base, body).await).await, (403, "TIMEOUT".into()));
    assert_eq!(b.notify.pending.lock().unwrap().last(), Some(&0));
    assert!(b.view.borrow().offers.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn accepted_offer_returns_an_id_and_nothing_received() {
    let (b, base) = receiver(NodeOpts::default()).await;
    answer_next(&b, true);
    let r = offer(&base, json!({"files":[file("a.txt", b"a"), file("b.txt", b"bb")]})).await;
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["received"], json!([0, 0]));
    assert!(uuid::Uuid::parse_str(v["transfer_id"].as_str().unwrap()).is_ok());
}

async fn accepted(b: &Node, base: &str, files: Value) -> String {
    answer_next(b, true);
    let v: Value = offer(base, json!({ "files": files })).await.json().await.unwrap();
    v["transfer_id"].as_str().unwrap().to_string()
}

async fn put(base: &str, id: &str, i: usize, range: &str, data: &[u8]) -> reqwest::Response {
    http()
        .put(format!("{base}/transfer/{id}/{i}"))
        .header("content-range", range)
        .body(data.to_vec())
        .send()
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn uploads_save_verified_files_in_the_sender_folder() {
    let (mut b, base) = receiver(NodeOpts::default()).await;
    let a = b"hello world".to_vec();
    let id = accepted(
        &b,
        &base,
        json!([file("../../bao cao.txt", &a), file("empty.bin", b""), file("x.txt", b"xyz")]),
    )
    .await;
    assert!(b.os.hidden.lock().unwrap().iter().any(|p| p.ends_with(".polym-incoming")));

    let h = http().head(format!("{base}/transfer/{id}/0")).send().await.unwrap();
    assert_eq!(h.headers()["polym-received"], "0");
    assert_eq!(code_of(put(&base, &id, 0, "bytes 5-10/11", &a[5..]).await).await.0, 409);
    let r = put(&base, &id, 0, "bytes 5-10/11", &a[5..]).await;
    assert_eq!(r.headers()["polym-received"], "0");
    assert_eq!(code_of(put(&base, &id, 0, "bytes 0-10/12", &a).await).await, (400, "BAD_RANGE".into()));

    let r = put(&base, &id, 0, "bytes 0-10/11", &a).await;
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["saved_as"], "bao cao.txt");
    let saved = b.root.join("An").join("bao cao.txt");
    assert_eq!(std::fs::read(&saved).unwrap(), a);

    let h = http().head(format!("{base}/transfer/{id}/0")).send().await.unwrap();
    assert_eq!(h.headers()["polym-received"], "11");
    assert!(h.headers().contains_key("polym-done"));

    assert_eq!(put(&base, &id, 1, "bytes */0", b"").await.status(), 200);
    assert_eq!(std::fs::read(b.root.join("An").join("empty.bin")).unwrap(), b"");

    let r = put(&base, &id, 2, "bytes 0-2/3", b"xyZ").await;
    assert_eq!(code_of(r).await, (422, "HASH_MISMATCH".into()));
    assert!(!b.root.join("An").join("x.txt").exists(), "file lệch băm không vào thư mục nhận");

    let v = until(&mut b.view, "done", |v| v.active.first().is_some_and(|t| t.state == State::Done)).await;
    let t = &v.active[0];
    assert_eq!(t.files[0].state, FileState::Done);
    assert_eq!(t.files[2].state, FileState::Failed);
    assert!(!b.root.join(".polym-incoming").join(&id).exists(), "phần dở đã dọn");
    let got = b.notify.received.lock().unwrap().clone();
    assert_eq!(got, vec![("An".to_string(), 2, b.root.join("An"))]);
    assert!(!b.state_dir.join(format!("{id}.json")).exists(), "xong thì xoá bản ghi");
}

#[tokio::test(flavor = "multi_thread")]
async fn clashing_names_get_a_number() {
    let (b, base) = receiver(NodeOpts::default()).await;
    std::fs::create_dir_all(b.root.join("An")).unwrap();
    std::fs::write(b.root.join("An").join("a.txt"), "old").unwrap();
    let id = accepted(&b, &base, json!([file("a.txt", b"new")])).await;
    put(&base, &id, 0, "bytes 0-2/3", b"new").await;
    assert_eq!(std::fs::read_to_string(b.root.join("An").join("a.txt")).unwrap(), "old");
    assert_eq!(std::fs::read_to_string(b.root.join("An").join("a (1).txt")).unwrap(), "new");
}

#[tokio::test(flavor = "multi_thread")]
async fn other_machines_cannot_touch_a_transfer() {
    let (b, base) = receiver(NodeOpts::default()).await;
    let id = accepted(&b, &base, json!([file("a.txt", b"a")])).await;
    let stranger = reqwest::Client::builder()
        .local_address("127.0.0.2".parse::<std::net::IpAddr>().unwrap())
        .build()
        .unwrap();
    let r = stranger
        .put(format!("{base}/transfer/{id}/0"))
        .header("content-range", "bytes 0-0/1")
        .body("a")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
    let r = stranger.delete(format!("{base}/transfer/{id}")).send().await.unwrap();
    assert_eq!(r.status(), 404);
    assert_eq!(code_of(put(&base, "nope", 0, "bytes 0-0/1", b"a").await).await.0, 404);
    assert_eq!(put(&base, &id, 0, "bytes 0-0/1", b"a").await.status(), 200, "máy gửi thật vẫn gửi được");
}

#[tokio::test(flavor = "multi_thread")]
async fn receiver_shows_progress_while_receiving() {
    let (mut b, base) = receiver(NodeOpts::default()).await;
    let data = vec![7u8; 4 * 1024 * 1024];
    let id = accepted(&b, &base, json!([file("big.bin", &data)])).await;
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Vec<u8>, std::io::Error>>(4);
    let body = reqwest::Body::wrap_stream(tokio_stream(rx));
    let req = http()
        .put(format!("{base}/transfer/{id}/0"))
        .header("content-range", format!("bytes 0-{}/{}", data.len() - 1, data.len()))
        .header("content-length", data.len())
        .body(body)
        .send();
    let sending = tokio::spawn(req);
    let chunks: Vec<_> = data.chunks(256 * 1024).collect();
    for chunk in &chunks[..8] {
        tx.send(Ok(chunk.to_vec())).await.unwrap();
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
    let v =
        until(&mut b.view, "progress", |v| v.active.first().is_some_and(|t| t.done > 0 && t.rate > 0)).await;
    assert_eq!(v.active[0].state, State::Receiving);
    assert!(v.active[0].eta.is_some());
    assert!(v.active[0].files[0].done > 0);
    for chunk in &chunks[8..] {
        tx.send(Ok(chunk.to_vec())).await.unwrap();
    }
    drop(tx);
    assert_eq!(sending.await.unwrap().unwrap().status(), 200);
}

fn tokio_stream(
    mut rx: tokio::sync::mpsc::Receiver<Result<Vec<u8>, std::io::Error>>,
) -> impl futures_util::Stream<Item = Result<Vec<u8>, std::io::Error>> {
    futures_util::stream::poll_fn(move |cx| rx.poll_recv(cx))
}
