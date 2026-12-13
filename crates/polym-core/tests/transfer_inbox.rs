use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use polym_core::error::LauncherError;
use polym_core::transfer::inbox::{self, META, MetaFrom, Saved, Sent};

fn from() -> MetaFrom {
    MetaFrom {
        user_id: "u-an".into(),
        name: "An".into(),
        email: "an@cty.vn".into(),
        peer_name: "may-an".into(),
    }
}

fn src(dir: &std::path::Path, name: &str, data: &[u8]) -> PathBuf {
    let p = dir.join("src").join(name);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, data).unwrap();
    p
}

#[test]
fn batch_ids_sort_by_time() {
    let t = time::macros::datetime!(2026-12-11 08:09:10 UTC);
    let id = inbox::batch_id(t);
    assert!(id.starts_with("20261211T080910Z-"), "{id}");
    assert_eq!(id.len(), "20261211T080910Z-".len() + 8);
}

#[test]
fn sending_writes_fresh_files_then_the_meta() {
    let tmp = tempfile::tempdir().unwrap();
    let share = tmp.path().join("P");
    let old = src(tmp.path(), "bao cao.xlsx", b"hello");
    let a_week_ago = SystemTime::now() - Duration::from_secs(7 * 86400);
    std::fs::File::options().write(true).open(&old).unwrap().set_modified(a_week_ago).unwrap();
    let missing = tmp.path().join("src").join("nope.txt");

    let mut moved = 0;
    let out = inbox::send(
        &share,
        "u-binh",
        "b1",
        from(),
        "2026-12-11T08:00:00Z".into(),
        &[old, missing],
        &mut |n| moved += n,
    )
    .unwrap();
    assert!(matches!(out[0], Sent::Copied(_)));
    assert!(matches!(out[1], Sent::Failed(LauncherError::P2pFileRead)));
    assert_eq!(moved, 5);

    let dir = share.join("_inbox").join("u-binh").join("b1");
    let copied = dir.join("bao cao.xlsx");
    assert_eq!(std::fs::read(&copied).unwrap(), b"hello");
    let age =
        SystemTime::now().duration_since(std::fs::metadata(&copied).unwrap().modified().unwrap()).unwrap();
    assert!(age < Duration::from_secs(3600), "ngày sửa phải là hôm nay, không giữ ngày cũ");

    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join(META)).unwrap()).unwrap();
    assert_eq!(meta["version"], 1);
    assert_eq!(meta["from"]["user_id"], "u-an");
    assert_eq!(meta["sent_at"], "2026-12-11T08:00:00Z");
    assert_eq!(meta["files"].as_array().unwrap().len(), 1);
    assert_eq!(meta["files"][0]["size"], 5);

    let batches = inbox::list(&share, "u-binh").unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].meta.from.name, "An");
}

#[test]
fn listing_skips_batches_without_meta_and_missing_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let share = tmp.path().join("P");
    assert!(inbox::list(&share, "u-binh").unwrap().is_empty());
    std::fs::create_dir_all(share.join("_inbox").join("u-binh").join("half")).unwrap();
    std::fs::write(share.join("_inbox").join("u-binh").join("half").join("a.txt"), "a").unwrap();
    let v2 = share.join("_inbox").join("u-binh").join("v2");
    std::fs::create_dir_all(&v2).unwrap();
    std::fs::write(
        v2.join(META),
        r#"{"version":2,"from":{"user_id":"","name":"","email":"","peer_name":""},"sent_at":"","files":[]}"#,
    )
    .unwrap();
    assert!(inbox::list(&share, "u-binh").unwrap().is_empty());
}

#[test]
fn saving_checks_and_removes_from_the_mailbox() {
    let tmp = tempfile::tempdir().unwrap();
    let share = tmp.path().join("P");
    let files = [
        src(tmp.path(), "a.txt", b"aaa"),
        src(tmp.path(), "b.txt", b"bbb"),
        src(tmp.path(), "c.txt", b"ccc"),
    ];
    inbox::send(&share, "u-binh", "b1", from(), "t".into(), &files, &mut |_| {}).unwrap();
    let batch = inbox::list(&share, "u-binh").unwrap().remove(0);
    let dest = tmp.path().join("Downloads").join("Polym").join("An");
    std::fs::create_dir_all(&dest).unwrap();
    std::fs::write(dest.join("a.txt"), "mine").unwrap();

    let Saved::To(p) = inbox::save(&batch, 0, &dest, &mut |_| {}).unwrap() else { panic!() };
    assert_eq!(p, dest.join("a (1).txt"));
    assert_eq!(std::fs::read(&p).unwrap(), b"aaa");
    assert!(!batch.dir.join("a.txt").exists());

    std::fs::write(batch.dir.join("b.txt"), "XXX").unwrap();
    assert_eq!(inbox::save(&batch, 1, &dest, &mut |_| {}).err(), Some(LauncherError::InboxHashMismatch));
    assert!(batch.dir.join("b.txt").exists(), "file lệch băm giữ lại trong hộp thư");
    assert!(!dest.join("b.txt").exists());

    std::fs::remove_file(batch.dir.join("c.txt")).unwrap();
    assert!(matches!(inbox::save(&batch, 2, &dest, &mut |_| {}).unwrap(), Saved::Gone));

    inbox::finish(&batch);
    assert!(batch.dir.exists(), "còn b.txt nên giữ batch");
    std::fs::remove_file(batch.dir.join("b.txt")).unwrap();
    inbox::finish(&batch);
    assert!(!batch.dir.exists());
    assert!(share.join("_inbox").join("u-binh").exists(), "luôn giữ thư mục của người dùng");
}
