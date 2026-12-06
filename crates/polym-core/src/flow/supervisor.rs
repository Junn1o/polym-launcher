use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

use super::state::{AppState, ConnectedInfo, Notice, RegisterStep, Snapshot};
use crate::error::LauncherError;
use crate::features::FeatureSource;
use crate::netbird::classify::{Signal, classify};
use crate::netbird::status::NetbirdStatus;
use crate::netbird::{NetbirdCli, UpEvent, UpExit, UpOutcome, UpRun};
use crate::onboard::Onboard;
use crate::site::Site;

pub const POLL_INTERVAL: Duration = Duration::from_millis(1500);
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);
pub const AFTER_APPROVE_WINDOW: Duration = Duration::from_secs(30);
pub const AFTER_APPROVE_RETRY: Duration = Duration::from_secs(5);
pub const AFTER_REGISTER_DELAY: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub struct Deps {
    pub site: Site,
    pub cli: Arc<dyn NetbirdCli>,
    pub onboard: Arc<dyn Onboard>,
    pub features: Arc<dyn FeatureSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApproveOrigin {
    Auto,
    Menu,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    LoginStart,
    RestartLogin,
    RegisterOpen,
    RegisterCancel,
    RegisterDone { email: String },
    Approved,
    Retry,
}

pub struct Supervisor {
    deps: Deps,
    state: AppState,
    snapshot: watch::Sender<Snapshot>,
    up: Option<UpRun>,
    up_started: Option<Instant>,
    timed_out: bool,
    approved_at: Option<Instant>,
    retry_at: Option<Instant>,
    login_after_register: Option<(Instant, String)>,
    pending_email: Option<String>,
}

pub fn spawn(deps: Deps) -> (mpsc::UnboundedSender<Command>, watch::Receiver<Snapshot>) {
    let approve_menu = deps.features.approve_pending();
    let (snap_tx, snap_rx) = watch::channel(Snapshot::new(&AppState::Starting, approve_menu));
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
    let sup = Supervisor {
        deps,
        state: AppState::Starting,
        snapshot: snap_tx,
        up: None,
        up_started: None,
        timed_out: false,
        approved_at: None,
        retry_at: None,
        login_after_register: None,
        pending_email: None,
    };
    tokio::spawn(sup.run(cmd_rx));
    (cmd_tx, snap_rx)
}

async fn next_up_event(up: &mut Option<UpRun>) -> Option<UpEvent> {
    match up {
        Some(run) => run.events.recv().await,
        None => std::future::pending().await,
    }
}

async fn sleep_opt(at: Option<Instant>) {
    match at {
        Some(at) => sleep_until(at).await,
        None => std::future::pending().await,
    }
}

impl Supervisor {
    async fn run(mut self, mut commands: mpsc::UnboundedReceiver<Command>) {
        self.startup().await;
        let mut next_poll = Instant::now() + POLL_INTERVAL;
        loop {
            let polling = self.up.is_some() || self.state == AppState::Connecting;
            let deadline = self.up_started.filter(|_| self.up.is_some()).map(|t| t + LOGIN_TIMEOUT);
            let register_at = self.login_after_register.as_ref().map(|(at, _)| *at);
            tokio::select! {
                cmd = commands.recv() => match cmd {
                    Some(cmd) => self.handle(cmd).await,
                    None => break,
                },
                ev = next_up_event(&mut self.up) => self.on_up_event(ev).await,
                _ = sleep_until(next_poll), if polling => {
                    self.poll().await;
                    next_poll = Instant::now() + POLL_INTERVAL;
                },
                _ = sleep_opt(deadline) => self.on_timeout(),
                _ = sleep_opt(self.retry_at) => {
                    self.retry_at = None;
                    self.start_up(None).await;
                },
                _ = sleep_opt(register_at) => {
                    if let Some((_, email)) = self.login_after_register.take() {
                        self.start_up(Some(email)).await;
                    }
                },
            }
            if !(self.up.is_some() || self.state == AppState::Connecting) {
                next_poll = Instant::now() + POLL_INTERVAL;
            }
        }
        self.kill_up();
    }

    fn set(&mut self, state: AppState) {
        if state != self.state {
            tracing::info!(from = self.state.name(), to = state.name(), "đổi trạng thái");
        }
        self.state = state;
        let snap = Snapshot::new(&self.state, self.deps.features.approve_pending());
        self.snapshot.send_replace(snap);
    }

    fn kill_up(&mut self) {
        if let Some(run) = self.up.take() {
            let _ = run.kill.send(());
        }
        self.up_started = None;
    }

    async fn startup(&mut self) {
        self.kill_up();
        self.retry_at = None;
        self.approved_at = None;
        self.login_after_register = None;
        self.set(AppState::Starting);
        if self.deps.cli.locate().is_none() {
            tracing::warn!("không tìm thấy NetBird");
            self.set(AppState::NotInstalled);
            return;
        }
        let status = match self.deps.cli.status().await {
            Ok(s) => s,
            Err(e) => return self.set(AppState::Error(e)),
        };
        let wanted = self.deps.site.management_url();
        if !status.management_url.is_empty() && !status.management_url.eq_ignore_ascii_case(&wanted) {
            tracing::warn!(current = %status.management_url, %wanted, "management URL sai, chạy lại netbird");
            if let Err(e) = self.deps.cli.down().await {
                return self.set(AppState::Error(e));
            }
            self.start_up(None).await;
            return;
        }
        let signal = classify(None, &status);
        self.apply(signal, &status, None).await;
    }

    async fn start_up(&mut self, email: Option<String>) {
        if self.up.is_some() {
            tracing::info!("netbird up đang chạy, bỏ qua yêu cầu mới");
            return;
        }
        self.timed_out = false;
        self.pending_email = email.clone();
        match self.deps.cli.up(&self.deps.site.management_url()).await {
            Ok(run) => {
                self.up = Some(run);
                self.up_started = Some(Instant::now());
                self.set(AppState::LoggingIn { login_url: None, email });
            }
            Err(LauncherError::NetbirdNotInstalled) => self.set(AppState::NotInstalled),
            Err(e) => self.set(AppState::Error(e)),
        }
    }

    async fn handle(&mut self, cmd: Command) {
        tracing::debug!(?cmd, "lệnh");
        match cmd {
            Command::LoginStart => {
                self.approved_at = None;
                self.start_up(None).await;
            }
            Command::RestartLogin => {
                let email = self.pending_email.clone();
                self.kill_up();
                self.start_up(email).await;
            }
            Command::RegisterOpen => {
                if matches!(self.state, AppState::Welcome { .. } | AppState::Error(_)) {
                    self.set(AppState::Register(RegisterStep::Editing));
                }
            }
            Command::RegisterCancel => {
                if matches!(self.state, AppState::Register(_)) {
                    self.login_after_register = None;
                    self.set(AppState::Welcome { notice: None });
                }
            }
            Command::RegisterDone { email } => {
                self.set(AppState::Register(RegisterStep::Done(email.clone())));
                self.login_after_register = Some((Instant::now() + AFTER_REGISTER_DELAY, email));
            }
            Command::Approved => {
                self.approved_at = Some(Instant::now());
                self.retry_at = None;
                self.start_up(None).await;
            }
            Command::Retry => match self.state {
                AppState::Error(
                    LauncherError::LoginTimeout
                    | LauncherError::LoginFailed
                    | LauncherError::ApprovedStillPending,
                ) => {
                    self.approved_at = None;
                    self.start_up(None).await;
                }
                AppState::Error(LauncherError::OnboardUnreachable) => self.resolve_ambiguous().await,
                _ => self.startup().await,
            },
        }
    }

    async fn on_up_event(&mut self, ev: Option<UpEvent>) {
        match ev {
            Some(UpEvent::LoginUrl(url)) => {
                if let AppState::LoggingIn { email, .. } = &self.state {
                    let email = email.clone();
                    self.set(AppState::LoggingIn { login_url: Some(url), email });
                }
            }
            Some(UpEvent::Exited(outcome)) => {
                self.up = None;
                self.up_started = None;
                self.on_up_exit(outcome).await;
            }
            None => {
                self.up = None;
                self.up_started = None;
                let outcome =
                    UpOutcome { login_url: None, exit: UpExit::Failed(None), output_tail: String::new() };
                self.on_up_exit(outcome).await;
            }
        }
    }

    async fn on_up_exit(&mut self, outcome: UpOutcome) {
        if self.timed_out {
            self.timed_out = false;
            self.set(AppState::Error(LauncherError::LoginTimeout));
            return;
        }
        if outcome.exit == UpExit::Killed {
            return;
        }
        let status = match self.deps.cli.status().await {
            Ok(s) => s,
            Err(e) => return self.set(AppState::Error(e)),
        };
        let signal = classify(Some(&outcome), &status);
        self.apply(signal, &status, Some(&outcome)).await;
    }

    async fn apply(&mut self, signal: Signal, status: &NetbirdStatus, up: Option<&UpOutcome>) {
        tracing::info!(?signal, daemon = ?status.daemon_status, "trạng thái NetBird");
        match signal {
            Signal::Connected => {
                self.approved_at = None;
                self.set(AppState::Connected(connected_info(status)));
            }
            Signal::Connecting => self.set(AppState::Connecting),
            Signal::NeedsLogin => {
                if up.is_none() {
                    self.set(AppState::Welcome { notice: None });
                }
            }
            Signal::SessionExpired => self.set(AppState::Welcome { notice: Some(Notice::SessionExpired) }),
            Signal::Pending => self.on_pending(),
            Signal::Blocked => self.set(AppState::Blocked),
            Signal::LoginFailed => self.set(AppState::Error(LauncherError::LoginFailed)),
            Signal::Ambiguous => self.resolve_ambiguous().await,
        }
    }

    fn on_pending(&mut self) {
        match self.approved_at {
            Some(at) if at.elapsed() < AFTER_APPROVE_WINDOW => {
                tracing::info!("đã duyệt nhưng NetBird vẫn báo chờ duyệt, thử lại sau 5 s");
                self.retry_at = Some(Instant::now() + AFTER_APPROVE_RETRY);
            }
            Some(_) => {
                self.approved_at = None;
                self.set(AppState::Error(LauncherError::ApprovedStillPending));
            }
            None => self.set(AppState::Pending),
        }
    }

    async fn resolve_ambiguous(&mut self) {
        match self.deps.onboard.pending().await {
            Ok(list) if !list.is_empty() => self.on_pending(),
            Ok(_) => {
                if self.approved_at.is_some() {
                    self.on_pending();
                } else {
                    self.set(AppState::Welcome { notice: Some(Notice::LoginIncomplete) });
                }
            }
            Err(e) => {
                tracing::warn!(code = e.code(), "không hỏi được danh sách chờ duyệt");
                self.set(AppState::Error(LauncherError::OnboardUnreachable));
            }
        }
    }

    async fn poll(&mut self) {
        let status = match self.deps.cli.status().await {
            Ok(s) => s,
            Err(e) => {
                tracing::debug!(code = e.code(), "poll status lỗi");
                return;
            }
        };
        match classify(None, &status) {
            Signal::Connected => {
                self.kill_up();
                self.approved_at = None;
                self.set(AppState::Connected(connected_info(&status)));
            }
            Signal::Connecting if self.up.is_some() => self.set(AppState::Connecting),
            signal if self.up.is_none() => self.apply(signal, &status, None).await,
            _ => {}
        }
    }

    fn on_timeout(&mut self) {
        tracing::warn!("quá 5 phút chưa đăng nhập xong");
        self.timed_out = true;
        if let Some(run) = self.up.as_mut() {
            let (tx, _) = tokio::sync::oneshot::channel();
            let kill = std::mem::replace(&mut run.kill, tx);
            let _ = kill.send(());
        }
        self.up_started = None;
    }
}

fn connected_info(status: &NetbirdStatus) -> ConnectedInfo {
    ConnectedInfo {
        ip: status.ip_address().to_string(),
        name: status.short_name().to_string(),
        peers_online: status.peers_connected,
    }
}
