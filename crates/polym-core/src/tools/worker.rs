use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use polym_toolcfg::ToolConfig;
use tokio::sync::{broadcast, mpsc, watch};
use tokio::time::{Instant, sleep_until};

use crate::drives::{DriveKind, DriveState, DrivesSnapshot};
use crate::error::LauncherError;
use crate::flow::state::Snapshot;
use crate::tools::launch::{Context, check, plan};
use crate::tools::runs::{Run, RunError, RunEvent, RunRegistry, RunState, RunView, now};
use crate::tools::view::{build, visible};
use crate::tools::{
    ConfigError, FeaturesView, LogLine, Output, Platform, ProcessOs, ToolCache, ToolFs, ToolsView, UiView,
};

pub const RELOAD_EVERY: Duration = Duration::from_secs(300);
pub const READ_TIMEOUT: Duration = Duration::from_secs(10);
pub const ICON_MAX: u64 = 512 * 1024;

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
    pub runs: RunRegistry,
}

pub(crate) struct Shared {
    pub deps: ToolsDeps,
    pub state: Mutex<State>,
    pub view: watch::Sender<ToolsView>,
    pub events: broadcast::Sender<RunEvent>,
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
    v.running = st.runs.running_tools();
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
            runs: RunRegistry::default(),
        };
        let initial = render(&state, deps.platform);
        let (view, _) = watch::channel(initial);
        let (events, _) = broadcast::channel(256);
        let shared = Arc::new(Shared {
            deps,
            state: Mutex::new(state),
            view,
            events,
            reading: AtomicBool::new(false),
        });
        let (tx, rx) = mpsc::unbounded_channel();
        tokio::spawn(watch_config(Arc::clone(&shared), drives, net, rx));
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

    // research.md R10: only png/svg/ico from the tool drive, at most ICON_MAX bytes; anything else gets the default.
    pub async fn icon(&self, tool_id: &str) -> Option<Vec<u8>> {
        let path = {
            let st = self.shared.state.lock().unwrap();
            let rel = st.config.as_ref()?.tools.iter().find(|t| t.id == tool_id)?.icon.clone()?;
            let ext = rel.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
            if rel.starts_with("lucide:") || !matches!(ext.as_str(), "png" | "svg" | "ico") {
                return None;
            }
            PathBuf::from(format!("{}:\\{}", st.tool_letter, rel.replace('/', "\\")))
        };
        let fs = Arc::clone(&self.shared.deps.fs);
        let job = tokio::task::spawn_blocking(move || fs.read_icon(&path, ICON_MAX).ok());
        tokio::time::timeout(self.shared.deps.read_timeout, job).await.ok()?.ok()?
    }

    pub fn events(&self) -> broadcast::Receiver<RunEvent> {
        self.shared.events.subscribe()
    }

    pub fn list_runs(&self) -> Vec<RunView> {
        self.shared.state.lock().unwrap().runs.views()
    }

    pub fn run_log(&self, run_id: u64) -> Vec<LogLine> {
        let st = self.shared.state.lock().unwrap();
        st.runs.get(run_id).map(|r| r.lines.iter().cloned().collect()).unwrap_or_default()
    }

    pub fn close_run(&self, run_id: u64) {
        self.shared.state.lock().unwrap().runs.close(run_id);
    }

    pub fn mark_seen(&self, run_id: u64) {
        self.shared.state.lock().unwrap().runs.mark_seen(run_id);
    }

    pub fn stop(&self, run_id: u64) {
        let mut st = self.shared.state.lock().unwrap();
        if let Some(run) = st.runs.get_mut(run_id)
            && let Some(stop) = &run.stopper
        {
            run.stopped_by_user = true;
            stop();
        }
    }

    // Starts one run of a tool; the confirmation for a second run of a busy tool is the UI's (spec FR-035).
    pub async fn run(&self, tool_id: &str) -> Result<u64, RunError> {
        let shared = &self.shared;
        let (tool, spec, id) = {
            let mut st = shared.state.lock().unwrap();
            if !st.drive_ready {
                return Err(RunError::new(LauncherError::ToolDriveNotReady));
            }
            let cfg = st.config.as_ref().ok_or(RunError::new(LauncherError::ToolEntryMissing))?;
            let tool = cfg
                .tools
                .iter()
                .find(|t| t.id == tool_id && visible(t, shared.deps.platform))
                .cloned()
                .ok_or(RunError::new(LauncherError::ToolEntryMissing))?;
            let runtimes = cfg.runtimes.clone();
            let id = st.runs.next_id();
            let c = Context {
                tool_letter: st.tool_letter,
                share_letter: st.share_letter,
                email: st.email.as_deref(),
                run_dir: &shared.deps.run_dir,
                run_id: id,
            };
            let spec = plan(&tool, &runtimes, &c).map_err(RunError::new)?;
            (tool, spec, id)
        };

        let (fs, process) = (Arc::clone(&shared.deps.fs), Arc::clone(&shared.deps.process));
        let job_spec = spec.clone();
        let kind = tool.kind;
        let spawned = tokio::task::spawn_blocking(move || {
            check(kind, &job_spec, fs.as_ref()).map_err(RunError::new)?;
            process
                .spawn(&job_spec)
                .map_err(|w| RunError { code: LauncherError::ToolStartFailed, win32: Some(w) })
        })
        .await
        .unwrap_or(Err(RunError::new(LauncherError::ToolStartFailed)));

        let mut view = RunView {
            id,
            tool_id: tool.id.clone(),
            tool_name: tool.name.clone(),
            console: tool.console,
            state: RunState::Running,
            exit_code: None,
            stderr_tail: Vec::new(),
            error_seen: false,
            error: None,
            started_at: now().unwrap_or_default(),
            ended_at: None,
        };
        let mut running = match spawned {
            Ok(r) => r,
            Err(e) => {
                if e.code == LauncherError::ToolStartFailed {
                    tracing::warn!(tool = %tool.id, run = id, win32 = ?e.win32, "không mở được công cụ");
                    view.state = RunState::StartFailed;
                    view.error = Some(e);
                    view.ended_at = view.started_at.clone().into();
                    shared.state.lock().unwrap().runs.insert(Run {
                        view,
                        lines: Default::default(),
                        stopper: None,
                        stopped_by_user: false,
                        started: std::time::Instant::now(),
                    });
                }
                return Err(e);
            }
        };

        tracing::info!(tool = %tool.id, run = id, "bắt đầu chạy công cụ");
        let output = running.take_output();
        shared.state.lock().unwrap().runs.insert(Run {
            view: view.clone(),
            lines: Default::default(),
            stopper: Some(running.stopper()),
            stopped_by_user: false,
            started: std::time::Instant::now(),
        });
        let _ = shared.events.send(RunEvent::Started { run: view });
        shared.publish();

        let pump = output.map(|rx| tokio::spawn(pump_lines(Arc::clone(shared), id, rx)));
        let stderr_file = match spec.output {
            Output::StderrFile(p) => Some(p),
            Output::Piped => None,
        };
        let shared = Arc::clone(shared);
        tokio::spawn(async move {
            let code = tokio::task::spawn_blocking(move || running.wait()).await.unwrap_or(-1);
            if let Some(p) = pump {
                let _ = p.await;
            }
            let ended = shared.state.lock().unwrap().runs.finish(id, code, stderr_file.as_deref());
            if let Some(run) = ended {
                let _ = shared.events.send(RunEvent::Ended { run });
            }
            shared.publish();
        });
        Ok(id)
    }
}

// Lines reach the UI in batches every 100 ms so a chatty tool cannot flood the IPC (research.md R7).
async fn pump_lines(shared: Arc<Shared>, id: u64, mut rx: mpsc::UnboundedReceiver<LogLine>) {
    let mut tick = tokio::time::interval(Duration::from_millis(100));
    let mut batch = Vec::new();
    loop {
        tokio::select! {
            line = rx.recv() => match line {
                Some(l) => batch.push(l),
                None => break,
            },
            _ = tick.tick() => flush(&shared, id, &mut batch),
        }
    }
    flush(&shared, id, &mut batch);
}

fn flush(shared: &Shared, id: u64, batch: &mut Vec<LogLine>) {
    if batch.is_empty() {
        return;
    }
    let lines = std::mem::take(batch);
    shared.state.lock().unwrap().runs.push_lines(id, &lines);
    let _ = shared.events.send(RunEvent::Lines { run_id: id, lines });
}

type ReadResult = Option<io::Result<String>>;

async fn watch_config(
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
                            let unsupported_schema = errors.iter().any(|e| e.unsupported_schema);
                            tracing::warn!(
                                ?lines,
                                unsupported_schema,
                                "cấu hình công cụ có lỗi, giữ bản hợp lệ gần nhất"
                            );
                            st.config_error = Some(ConfigError { lines, unsupported_schema });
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
