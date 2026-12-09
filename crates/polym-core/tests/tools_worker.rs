mod support;

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

use polym_core::drives::DriveState;
use polym_core::tools::ToolsView;
use support::{FakeToolFs, Opts, VALID, drives, rig, until};

fn tool_ids(v: &ToolsView) -> Vec<String> {
    v.categories.iter().flat_map(|c| c.tools.iter().map(|t| t.id.clone())).collect()
}

#[tokio::test]
async fn cache_gives_tools_before_the_drive_is_ready() {
    let mut r = rig(FakeToolFs::default(), Opts { cache: Some(VALID), ..Opts::default() });
    let v = until(&mut r.view, |v| !v.categories.is_empty()).await;
    assert!(!v.drive_ready);
    assert_eq!(v.ui.title, "Xưởng");
    assert_eq!(tool_ids(&v), ["hello"]);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(r.fs.reads(), 0, "không đọc ổ khi ổ tool chưa Connected");
}

#[tokio::test]
async fn reads_the_tool_drive_once_it_connects_and_caches_the_text() {
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", VALID), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    let v = until(&mut r.view, |v| v.drive_ready).await;
    assert_eq!(tool_ids(&v), ["hello"]);
    assert_eq!(r.cache.get().as_deref(), Some(VALID));
}

#[tokio::test]
async fn unchanged_text_is_not_parsed_or_stored_again() {
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", VALID), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;
    r.handle.refresh();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(r.fs.reads(), 2);
    assert_eq!(r.cache.stores.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_read_past_the_timeout_means_not_ready_not_a_broken_file() {
    let fs = FakeToolFs::with_config(r"T:\launcher.toml", VALID);
    *fs.delay.lock().unwrap() = Duration::from_millis(600);
    let r = rig(fs, Opts { cache: Some(VALID), read_timeout: Duration::from_millis(100), ..Opts::default() });
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let v = r.view.borrow().clone();
    assert!(!v.drive_ready);
    assert!(v.config_error.is_none());
    assert_eq!(tool_ids(&v), ["hello"]);

    // The stuck read is still running: a refresh must not start a second one.
    r.handle.refresh();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(r.fs.reads(), 1);
}

#[tokio::test]
async fn leaving_connected_marks_the_drive_not_ready() {
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", VALID), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;
    r.drives.send(drives(DriveState::Waiting, 'T')).unwrap();
    let v = until(&mut r.view, |v| !v.drive_ready).await;
    assert_eq!(tool_ids(&v), ["hello"], "vẫn giữ bộ công cụ");
}

#[tokio::test]
async fn follows_the_tool_drive_letter() {
    let mut r = rig(FakeToolFs::with_config(r"U:\launcher.toml", VALID), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'U')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;
}

#[tokio::test]
async fn override_path_is_read_without_the_drive() {
    let fs = FakeToolFs::with_config("/tmp/polym/launcher.toml", VALID);
    let o = Opts { config_override: Some(PathBuf::from("/tmp/polym/launcher.toml")), ..Opts::default() };
    let mut r = rig(fs, o);
    let v = until(&mut r.view, |v| v.drive_ready).await;
    assert_eq!(tool_ids(&v), ["hello"]);
}
