mod support;

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use polym_core::drives::{DriveKind, DriveState, DriveStatus, DrivesSnapshot};
use polym_core::flow::state::{AppState, Snapshot};
use polym_core::tools::worker::{ToolsDeps, ToolsHandle};
use polym_core::tools::{FeaturesView, Platform, ToolsView};
use support::{FakeProcessOs, FakeToolFs, MemCache};
use tokio::sync::watch;

pub const VALID: &str = r##"schema = 1

[ui]
title = "Xưởng"

[[category]]
id = "util"
name = "Tiện ích"

[[tool]]
id = "hello"
name = "Hello"
category = "util"
kind = "exe"
entry = "hello/hello.exe"
"##;

pub fn drives(tool: DriveState, tool_letter: char) -> DrivesSnapshot {
    let status = |kind, letter, state| DriveStatus { kind, letter, state, error: None };
    DrivesSnapshot {
        drives: vec![
            status(DriveKind::Share, 'P', DriveState::Connected),
            status(DriveKind::Release, 'R', DriveState::Connected),
            status(DriveKind::Tool, tool_letter, tool),
        ],
        server: None,
        busy: false,
    }
}

pub struct Rig {
    pub fs: Arc<FakeToolFs>,
    pub process: Arc<FakeProcessOs>,
    pub cache: Arc<MemCache>,
    pub features: Arc<Mutex<Vec<FeaturesView>>>,
    pub drives: watch::Sender<DrivesSnapshot>,
    pub net: watch::Sender<Snapshot>,
    pub handle: ToolsHandle,
    pub view: watch::Receiver<ToolsView>,
    pub _dir: tempfile::TempDir,
}

pub struct Opts {
    pub cache: Option<&'static str>,
    pub tool: DriveState,
    pub reload_every: Duration,
    pub read_timeout: Duration,
    pub config_override: Option<PathBuf>,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            cache: None,
            tool: DriveState::Waiting,
            reload_every: Duration::from_secs(3600),
            read_timeout: Duration::from_millis(300),
            config_override: None,
        }
    }
}

pub fn rig(fs: FakeToolFs, o: Opts) -> Rig {
    let fs = Arc::new(fs);
    let process = Arc::new(FakeProcessOs::default());
    let cache = Arc::new(o.cache.map(MemCache::with).unwrap_or_default());
    let features = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&features);
    let dir = tempfile::tempdir().unwrap();
    let deps = ToolsDeps {
        fs: fs.clone(),
        process: process.clone(),
        cache: cache.clone(),
        on_features: Box::new(move |f| seen.lock().unwrap().push(f)),
        platform: Platform::Windows,
        reload_every: o.reload_every,
        read_timeout: o.read_timeout,
        config_override: o.config_override,
        run_dir: dir.path().to_path_buf(),
    };
    let (drives_tx, drives_rx) = watch::channel(drives(o.tool, 'T'));
    let (net_tx, net_rx) = watch::channel(Snapshot::new(&AppState::Connecting, false, None));
    let handle = ToolsHandle::start(deps, drives_rx, net_rx);
    let view = handle.subscribe();
    Rig { fs, process, cache, features, drives: drives_tx, net: net_tx, handle, view, _dir: dir }
}

pub async fn until(view: &mut watch::Receiver<ToolsView>, pred: impl Fn(&ToolsView) -> bool) -> ToolsView {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            {
                let v = view.borrow_and_update();
                if pred(&v) {
                    return v.clone();
                }
            }
            view.changed().await.unwrap();
        }
    })
    .await
    .expect("view never matched")
}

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
