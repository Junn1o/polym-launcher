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

#[tokio::test]
async fn reloads_on_the_timer() {
    let o = Opts { reload_every: Duration::from_millis(300), ..Opts::default() };
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", VALID), o);
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;
    assert_eq!(r.fs.reads(), 1);
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(r.fs.reads(), 2);
}

#[tokio::test]
async fn refresh_reads_now_and_picks_up_changes() {
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", VALID), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;
    r.fs.set(r"T:\launcher.toml", &VALID.replace("Xưởng", "Mới"));
    r.handle.refresh();
    until(&mut r.view, |v| v.ui.title == "Mới").await;
}

#[tokio::test]
async fn new_flags_reach_the_supervisor() {
    let off = format!("{VALID}\n[features]\napprove_pending = false\n");
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", &off), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    let v = until(&mut r.view, |v| v.drive_ready).await;
    assert!(!v.features.approve_pending);
    assert!(v.features.send_file, "thiếu khoá thì bật");
    let seen = r.features.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(!seen[0].approve_pending);
}

#[tokio::test]
async fn no_config_keeps_every_flag_on() {
    let r = rig(FakeToolFs::default(), Opts::default());
    assert_eq!(r.view.borrow().features, polym_core::tools::FeaturesView::ALL_ON);
    assert!(r.features.lock().unwrap().is_empty());
}

#[tokio::test]
async fn cached_flags_apply_at_startup() {
    const OFF: &str = "schema = 1\n[features]\nrename_desktop = false\n";
    let r = rig(FakeToolFs::default(), Opts { cache: Some(OFF), ..Opts::default() });
    let seen = r.features.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(!seen[0].rename_desktop);
}

const ICONS: &str = r##"schema = 1

[[tool]]
id = "png"
name = "Png"
kind = "exe"
entry = "a/a.exe"
icon = "icons/a.png"

[[tool]]
id = "big"
name = "Big"
kind = "exe"
entry = "a/a.exe"
icon = "icons/big.svg"

[[tool]]
id = "lucide"
name = "Lucide"
kind = "exe"
entry = "a/a.exe"
icon = "lucide:wrench"

[[tool]]
id = "exe"
name = "Exe"
kind = "exe"
entry = "a/a.exe"
icon = "icons/evil.exe"
"##;

#[tokio::test]
async fn icons_are_read_from_the_drive_with_type_and_size_limits() {
    let fs = FakeToolFs::with_config(r"T:\launcher.toml", ICONS);
    fs.icons.lock().unwrap().insert(PathBuf::from(r"T:\icons\a.png"), vec![1, 2, 3]);
    fs.icons.lock().unwrap().insert(PathBuf::from(r"T:\icons\big.svg"), vec![0; 600 * 1024]);
    fs.icons.lock().unwrap().insert(PathBuf::from(r"T:\icons\evil.exe"), vec![9]);
    let mut r = rig(fs, Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;

    assert_eq!(r.handle.icon("png").await, Some(vec![1, 2, 3]));
    assert_eq!(r.handle.icon("big").await, None, "quá 512 KB");
    assert_eq!(r.handle.icon("lucide").await, None);
    assert_eq!(r.handle.icon("exe").await, None, "chỉ png/svg/ico");
    assert_eq!(r.handle.icon("nope").await, None);
}

const BROKEN: &str = "schema = 1\n[ui]\ntitle = \"Mới\"\n[[tool]]\nid = \"x\"\n";

#[tokio::test]
async fn a_broken_file_keeps_the_last_good_config() {
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", VALID), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;
    let stores = r.cache.stores();

    r.fs.set(r"T:\launcher.toml", BROKEN);
    r.handle.refresh();
    let v = until(&mut r.view, |v| v.config_error.is_some()).await;
    assert_eq!(v.ui.title, "Xưởng", "giữ bộ cũ");
    assert!(!v.categories.is_empty());
    let err = v.config_error.unwrap();
    assert_eq!(err.lines, [4], "dòng [[tool]] thiếu trường");
    assert!(!err.unsupported_schema);
    assert_eq!(r.cache.stores(), stores, "cache không đổi");

    r.fs.set(r"T:\launcher.toml", VALID);
    r.handle.refresh();
    until(&mut r.view, |v| v.config_error.is_none()).await;
}

#[tokio::test]
async fn a_broken_first_file_shows_the_error_with_no_tools() {
    let mut r = rig(FakeToolFs::with_config(r"T:\launcher.toml", BROKEN), Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    let v = until(&mut r.view, |v| v.config_error.is_some()).await;
    assert!(v.categories.is_empty());
}

#[tokio::test]
async fn a_newer_schema_is_flagged() {
    let mut r = rig(
        FakeToolFs::with_config(r"T:\launcher.toml", &VALID.replace("schema = 1", "schema = 2")),
        Opts::default(),
    );
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    let v = until(&mut r.view, |v| v.config_error.is_some()).await;
    assert!(v.config_error.unwrap().unsupported_schema);
}

#[tokio::test]
async fn unknown_fields_are_not_errors() {
    let mut r = rig(
        FakeToolFs::with_config(r"T:\launcher.toml", &format!("{VALID}\n[future]\nx = 1\n")),
        Opts::default(),
    );
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    let v = until(&mut r.view, |v| v.drive_ready).await;
    assert!(v.config_error.is_none());
}

#[tokio::test]
async fn restart_with_cache_while_the_file_is_broken_keeps_the_cached_tools() {
    let mut r = rig(
        FakeToolFs::with_config(r"T:\launcher.toml", BROKEN),
        Opts { cache: Some(VALID), ..Opts::default() },
    );
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    let v = until(&mut r.view, |v| v.config_error.is_some()).await;
    assert_eq!(v.ui.title, "Xưởng");
}
