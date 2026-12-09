use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use polym_toolcfg::ToolConfig;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

use crate::drives::{DriveKind, DriveState, DrivesSnapshot};
use crate::flow::state::Snapshot;
use crate::tools::view::build;
use crate::tools::{ConfigError, FeaturesView, Platform, ProcessOs, ToolCache, ToolFs, ToolsView, UiView};

pub const RELOAD_EVERY: Duration = Duration::from_secs(300);
pub const READ_TIMEOUT: Duration = Duration::from_secs(10);

pub struct ToolsDeps {
    pub fs: Arc<dyn ToolFs>,
    pub process: Arc<dyn ProcessOs>,
    pub cache: Arc<dyn ToolCache>,
    // Called with the flags of every newly accepted config, so the supervisor can show or hide its menus.
    pub on_features: Box<dyn Fn(FeaturesView) + Send + Sync>,
    pub platform: Platform,
    pub reload_every: Duration,
    pub read_timeout: Duration,
    // POLYM_LAUNCHER_TOML: read this file instead of the tool drive, for development.
    pub config_override: Option<PathBuf>,
    pub run_dir: PathBuf,
}

pub(crate) struct State {
    pub config: Option<ToolConfig>,
    pub source_text: Option<String>,
    pub config_error: Option<ConfigError>,
    pub drive_ready: bool,
    pub read_at: Option<String>,
    pub tool_letter: char,
    pub share_letter: char,
    pub tool_connected: bool,
    pub email: Option<String>,
}

pub(crate) struct Shared {
    pub deps: ToolsDeps,
    pub state: Mutex<State>,
    pub view: watch::Sender<ToolsView>,
    reading: AtomicBool,
}

impl Shared {
    pub fn publish(&self) {
        let view = {
            let st = self.state.lock().unwrap();
            render(&st, self.deps.platform)
        };
        self.view.send_if_modified(|v| {
            let changed = *v != view;
            *v = view;
            changed
        });
    }

    fn config_path(&self) -> Option<PathBuf> {
        if let Some(p) = &self.deps.config_override {
            return Some(p.clone());
        }
        let st = self.state.lock().unwrap();
        st.tool_connected.then(|| PathBuf::from(format!("{}:\\launcher.toml", st.tool_letter)))
    }
}

fn render(st: &State, os: Platform) -> ToolsView {
    let mut v = ToolsView::empty();
    v.drive_ready = st.drive_ready;
    v.config_error = st.config_error.clone();
    v.features = FeaturesView::from_config(st.config.as_ref());
    if let Some(cfg) = &st.config {
        v.ui = UiView {
            title: cfg.ui.title.clone(),
            accent: cfg.ui.accent.clone(),
            announcement: cfg.ui.announcement.clone(),
        };
        let layout = build(cfg, os);
        v.categories = layout.categories;
        v.pinned = layout.pinned;
    }
    v
}

enum Cmd {
    Refresh,
}

#[derive(Clone)]
pub struct ToolsHandle {
    pub(crate) shared: Arc<Shared>,
    tx: mpsc::UnboundedSender<Cmd>,
}

impl ToolsHandle {
    pub fn start(
        deps: ToolsDeps,
        drives: watch::Receiver<DrivesSnapshot>,
        net: watch::Receiver<Snapshot>,
    ) -> Self {
        let cached = deps.cache.load();
        let config = cached.as_deref().and_then(|t| polym_toolcfg::parse(t).ok());
        if config.is_some() {
            (deps.on_features)(FeaturesView::from_config(config.as_ref()));
        }
        let state = State {
            source_text: config.as_ref().and(cached),
            config,
            config_error: None,
            drive_ready: false,
            read_at: None,
            tool_letter: DriveKind::Tool.default_letter(),
            share_letter: DriveKind::Share.default_letter(),
            tool_connected: false,
            email: None,
        };
        let initial = render(&state, deps.platform);
        let (view, _) = watch::channel(initial);
        let shared =
            Arc::new(Shared { deps, state: Mutex::new(state), view, reading: AtomicBool::new(false) });
        let (tx, rx) = mpsc::unbounded_channel();
        tokio::spawn(run(Arc::clone(&shared), drives, net, rx));
        Self { shared, tx }
    }

    pub fn subscribe(&self) -> watch::Receiver<ToolsView> {
        self.shared.view.subscribe()
    }

    pub fn view(&self) -> ToolsView {
        self.shared.view.borrow().clone()
    }

    pub fn refresh(&self) {
        let _ = self.tx.send(Cmd::Refresh);
    }
}

type ReadResult = Option<io::Result<String>>;

async fn run(
    shared: Arc<Shared>,
    mut drives: watch::Receiver<DrivesSnapshot>,
    mut net: watch::Receiver<Snapshot>,
    mut cmds: mpsc::UnboundedReceiver<Cmd>,
) {
    let (done_tx, mut done_rx) = mpsc::unbounded_channel::<ReadResult>();
    let mut next = Instant::now() + shared.deps.reload_every;

    on_drives(&shared, &drives.borrow_and_update());
    on_net(&shared, &net.borrow_and_update());
    if start_read(&shared, &done_tx) {
        next = Instant::now() + shared.deps.reload_every;
    }

    loop {
        let read = tokio::select! {
            changed = drives.changed() => {
                if changed.is_err() {
                    break;
                }
                let snap = drives.borrow_and_update().clone();
                on_drives(&shared, &snap)
            }
            changed = net.changed() => {
                if changed.is_err() {
                    break;
                }
                on_net(&shared, &net.borrow_and_update());
                false
            }
            cmd = cmds.recv() => match cmd {
                Some(Cmd::Refresh) => true,
                None => break,
            },
            _ = sleep_until(next) => {
                next = Instant::now() + shared.deps.reload_every;
                true
            }
            Some(result) = done_rx.recv() => {
                apply(&shared, result);
                false
            }
        };
        if read && start_read(&shared, &done_tx) {
            next = Instant::now() + shared.deps.reload_every;
        }
    }
}

// Returns true when the tool drive just became readable (connected, or moved to another letter).
fn on_drives(shared: &Shared, snap: &DrivesSnapshot) -> bool {
    let tool = snap.get(DriveKind::Tool);
    let connected = tool.state == DriveState::Connected;
    let mut st = shared.state.lock().unwrap();
    let became = connected && (!st.tool_connected || st.tool_letter != tool.letter);
    st.tool_connected = connected;
    st.tool_letter = tool.letter;
    st.share_letter = snap.get(DriveKind::Share).letter;
    let lost = !connected && shared.deps.config_override.is_none() && st.drive_ready;
    if lost {
        st.drive_ready = false;
    }
    drop(st);
    if lost {
        shared.publish();
    }
    became
}

fn on_net(shared: &Shared, snap: &Snapshot) {
    if let Some(account) = &snap.account {
        shared.state.lock().unwrap().email = Some(account.email.clone());
    }
}

// research.md R2: one read at a time, off the async threads; a stuck read keeps the slot until it returns.
fn start_read(shared: &Arc<Shared>, done: &mpsc::UnboundedSender<ReadResult>) -> bool {
    let Some(path) = shared.config_path() else { return false };
    if shared.reading.swap(true, Ordering::SeqCst) {
        return false;
    }
    let (fs, timeout, done) = (Arc::clone(&shared.deps.fs), shared.deps.read_timeout, done.clone());
    let slot = Arc::clone(shared);
    tokio::spawn(async move {
        let job = tokio::task::spawn_blocking(move || {
            let r = fs.read_config(&path);
            slot.reading.store(false, Ordering::SeqCst);
            r
        });
        let result = tokio::time::timeout(timeout, job).await.ok().and_then(|j| j.ok());
        let _ = done.send(result);
    });
    true
}

fn apply(shared: &Shared, result: ReadResult) {
    let mut accepted = None;
    {
        let mut st = shared.state.lock().unwrap();
        match result {
            Some(Ok(text)) => {
                st.drive_ready = true;
                st.read_at = time::OffsetDateTime::now_utc()
                    .format(&time::format_description::well_known::Rfc3339)
                    .ok();
                if st.source_text.as_deref() != Some(text.as_str()) {
                    match polym_toolcfg::parse(&text) {
                        Ok(cfg) => {
                            if let Err(e) = shared.deps.cache.store(&text) {
                                tracing::warn!(error = %e, "không lưu được bản cấu hình công cụ");
                            }
                            accepted = Some(FeaturesView::from_config(Some(&cfg)));
                            st.config = Some(cfg);
                            st.config_error = None;
                            tracing::info!("đã nạp cấu hình công cụ mới");
                        }
                        Err(errors) => {
                            let lines: Vec<usize> = errors.iter().map(|e| e.line).collect();
                            tracing::warn!(?lines, "cấu hình công cụ có lỗi, giữ bản hợp lệ gần nhất");
                            st.config_error = Some(ConfigError { lines, unsupported_schema: false });
                        }
                    }
                    st.source_text = Some(text);
                }
            }
            Some(Err(e)) => {
                tracing::info!(error = %e, "không đọc được cấu hình công cụ");
                st.drive_ready = false;
            }
            None => {
                tracing::info!("đọc cấu hình công cụ quá thời gian");
                st.drive_ready = false;
            }
        }
    }
    if let Some(f) = accepted {
        (shared.deps.on_features)(f);
    }
    shared.publish();
}
