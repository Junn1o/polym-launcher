mod support;

use polym_core::transfer::store::{History, HistoryEntry, HistoryStatus};
use polym_core::transfer::{Direction, State, Via};
use support::transfer::{NodeOpts, node, peer, test_config, until};

const DAY: u64 = 86_400;

fn entry(id: &str, at: u64) -> HistoryEntry {
    HistoryEntry {
        id: id.into(),
        direction: Direction::Send,
        via: Via::Direct,
        peer_name: "Bình".into(),
        files: Vec::new(),
        total: 0,
        at,
        status: HistoryStatus::Done,
        error: None,
        folder: None,
    }
}

#[test]
fn newest_first_capped_and_aged_out() {
    let tmp = tempfile::tempdir().unwrap();
    let h = History::load(tmp.path().join("history.json"));
    let now = 100 * DAY;
    for i in 0..505 {
        h.push(entry(&i.to_string(), now - 1000 + i), now);
    }
    let list = h.list();
    assert_eq!(list.len(), 500);
    assert_eq!(list[0].id, "504");
    assert_eq!(list[499].id, "5", "bỏ các mục cũ nhất");

    h.push(entry("504", now), now);
    assert_eq!(h.list().len(), 500, "cùng một lần chỉ có một mục");

    let again = History::load(tmp.path().join("history.json"));
    assert_eq!(again.list(), h.list());

    let h = History::load(tmp.path().join("other.json"));
    h.push(entry("old", now - 91 * DAY), now);
    h.push(entry("new", now - DAY), now);
    assert_eq!(h.list().iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["new"]);
}

#[test]
fn a_broken_file_starts_empty() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("history.json");
    std::fs::write(&p, "not json").unwrap();
    assert!(History::load(p).list().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn every_ending_is_recorded_once_on_both_sides() {
    let mut b = node(NodeOpts::default());
    *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
    until(&mut b.view, "receiving", |v| v.receiving).await;
    let mut cfg = test_config();
    cfg.peer_port = b.handle.local_addr().unwrap().port();
    let mut a = node(NodeOpts { config: cfg, receive: false, ..Default::default() });
    *a.directory.peers.lock().unwrap() = vec![peer("pb", "Bình", "127.0.0.1")];
    let src = a.tmp.path().join("a.txt");
    std::fs::write(&src, "abc").unwrap();

    let answer = |accept: bool| {
        let h = b.handle.clone();
        let mut v = b.view.clone();
        tokio::spawn(async move {
            let o = until(&mut v, "offer", |v| !v.offers.is_empty()).await;
            h.answer(o.offers[0].id, accept);
        })
    };
    answer(true);
    let done = a.handle.send("pb", vec![src.clone()]).await.unwrap();
    until(&mut a.view, "done", |v| v.active.iter().any(|t| t.id == done && t.state == State::Done)).await;
    let no = answer(false);
    let declined = a.handle.send("pb", vec![src.clone()]).await.unwrap();
    no.await.unwrap();
    until(&mut a.view, "declined", |v| v.active.iter().any(|t| t.id == declined && t.state.is_final())).await;

    let sent = a.handle.history();
    assert_eq!(
        sent.iter().map(|e| (e.id.clone(), e.status)).collect::<Vec<_>>(),
        vec![(declined, HistoryStatus::Declined), (done, HistoryStatus::Done)]
    );
    assert_eq!(sent[1].peer_name, "Bình");
    assert_eq!(sent[1].files[0].name, "a.txt");
    assert_eq!(sent[1].total, 3);

    let got = b.handle.history();
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].direction, got[0].status), (Direction::Receive, HistoryStatus::Done));
    assert_eq!(got[0].folder.as_deref(), Some(b.root.join("An").as_path()));
    assert_eq!(got[0].files[0].saved_as.as_deref(), Some(b.root.join("An").join("a.txt").as_path()));
}
