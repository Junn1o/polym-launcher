use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

use super::state::{AppState, ConnectedInfo, Notice, RegisterStep, Snapshot};
use crate::error::LauncherError;
use crate::features::FeatureSource;
use crate::invite::client::{Invite, Invites};
use crate::invite::input::parse_invite_input;
use crate::netbird::classify::{Signal, classify};
use crate::netbird::status::NetbirdStatus;
use crate::netbird::{NetbirdCli, UpEvent, UpExit, UpOutcome, UpRun};
use crate::onboard::{Onboard, PendingAccount};
use crate::private::Private;
use crate::recovery::{AccountInfo, BlockedReason, MachineStore, ResetMode, ResetOptions};
use crate::secret::Secret;
use crate::site::Site;

pub const POLL_INTERVAL: Duration = Duration::from_millis(1500);
pub const CONNECTED_POLL_INTERVAL: Duration = Duration::from_secs(10);
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);
pub const AFTER_APPROVE_WINDOW: Duration = Duration::from_secs(30);
pub const AFTER_APPROVE_RETRY: Duration = Duration::from_secs(5);
pub const AFTER_REGISTER_DELAY: Duration = Duration::from_secs(2);
pub const AFTER_RESET_DELAY: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub struct Deps {
    pub site: Site,
    pub cli: Arc<dyn NetbirdCli>,
    pub onboard: Arc<dyn Onboard>,
    pub invites: Arc<dyn Invites>,
    pub features: Arc<dyn FeatureSource>,
    pub private: Arc<dyn Private>,
    pub store: Arc<dyn MachineStore>,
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
    ResetOpen,
    ResetCancel,
    PasswordChanged { email: Option<String> },
    // The user's "Ngắt kết nối": `netbird down`, the session is kept so "Kết nối" gets back in without a browser.
    Disconnect,
    // Sent by the background account task once `/me` answered.
    AccountLoaded(AccountInfo),
    // The tool panel accepted a launcher.toml with other `[features]`: publish the menus again.
    FeaturesChanged,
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
    login_after: Option<(Instant, String, Option<Notice>)>,
    pending_email: Option<String>,
    account: Option<AccountInfo>,
    tx: mpsc::UnboundedSender<Command>,
    enrolling: Arc<AtomicBool>,
}

// The front door for the UI layer: commands go to the supervisor task, request/response calls run here.
#[derive(Clone)]
pub struct Handle {
    deps: Deps,
    tx: mpsc::UnboundedSender<Command>,
    snapshot: watch::Receiver<Snapshot>,
    accepting: Arc<AtomicBool>,
    resetting: Arc<AtomicBool>,
}

struct BusyGuard(Arc<AtomicBool>);

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Handle {
    pub fn start(deps: Deps) -> Self {
        let (tx, snapshot) = spawn(deps.clone());
        Self {
            deps,
            tx,
            snapshot,
            accepting: Arc::new(AtomicBool::new(false)),
            resetting: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn deps(&self) -> &Deps {
        &self.deps
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.tx.send(cmd);
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<Snapshot> {
        self.snapshot.clone()
    }

    pub async fn invite_lookup(&self, input: &str) -> Result<Invite, LauncherError> {
        let token = parse_invite_input(input, &self.deps.site.domain).inspect_err(|_| {
            tracing::info!("chuỗi dán vào không phải link mời");
        })?;
        self.deps.invites.lookup(&token).await
    }

    pub async fn invite_accept(
        &self,
        input: &str,
        password: Secret,
        confirm: Secret,
    ) -> Result<String, LauncherError> {
        if self.accepting.swap(true, Ordering::SeqCst) {
            tracing::info!("bỏ qua yêu cầu tạo tài khoản trùng");
            return Err(LauncherError::Busy);
        }
        let _guard = BusyGuard(Arc::clone(&self.accepting));
        let token = parse_invite_input(input, &self.deps.site.domain)?;
        if !polym_pwpolicy::evaluate(password.expose(), confirm.expose()).ok() {
            return Err(LauncherError::WeakPassword);
        }
        drop(confirm);
        let invite = self.deps.invites.lookup(&token).await?;
        self.deps.invites.accept(&token, &password).await?;
        drop(password);
        self.send(Command::RegisterDone { email: invite.email.clone() });
        Ok(invite.email)
    }

    pub fn reset_options(&self) -> ResetOptions {
        let snap = self.snapshot();
        if let ("Connected", Some(account)) = (snap.state, &snap.account) {
            return match BlockedReason::of(account) {
                None => ResetOptions { mode: ResetMode::Online, accounts: vec![], blocked_reason: None },
                reason => ResetOptions { mode: ResetMode::None, accounts: vec![], blocked_reason: reason },
            };
        }
        let store = &self.deps.store;
        let accounts = store.entries().map(|e| e.emails()).unwrap_or_default();
        if !accounts.is_empty() {
            return ResetOptions { mode: ResetMode::Key, accounts, blocked_reason: None };
        }
        let blocked_reason = store.last_account().as_ref().and_then(BlockedReason::of);
        ResetOptions { mode: ResetMode::None, accounts, blocked_reason }
    }

    // Sets a new password without the old one. The new password and the key only live in memory.
    pub async fn password_reset(
        &self,
        email: Option<String>,
        password: Secret,
        confirm: Secret,
    ) -> Result<(), LauncherError> {
        if self.resetting.swap(true, Ordering::SeqCst) {
            tracing::info!("bỏ qua yêu cầu đặt lại mật khẩu trùng");
            return Err(LauncherError::Busy);
        }
        let _guard = BusyGuard(Arc::clone(&self.resetting));
        if !polym_pwpolicy::evaluate(password.expose(), confirm.expose()).ok() {
            return Err(LauncherError::WeakPassword);
        }
        drop(confirm);
        let snap = self.snapshot();
        let (path, result) = if snap.state == "Connected" {
            self.reset_online(snap.account.map(|a| a.email), &password).await
        } else {
            ("key", self.reset_with_key(email.as_deref(), &password).await.map(Some))
        };
        drop(password);
        match &result {
            Ok(email) => {
                tracing::info!(path, email = email.as_deref().unwrap_or(""), "đã đặt lại mật khẩu");
                self.send(Command::PasswordChanged { email: email.clone() });
            }
            Err(e) => tracing::warn!(path, code = e.code(), "đặt lại mật khẩu thất bại"),
        }
        result.map(|_| ())
    }

    // Inside the VPN the gateway knows the caller from the peer IP. If it no longer does (the tunnel just
    // dropped), the machine's key still works over the public onboard route.
    async fn reset_online(
        &self,
        email: Option<String>,
        password: &Secret,
    ) -> (&'static str, Result<Option<String>, LauncherError>) {
        let email = email.or_else(|| self.deps.store.last_account().map(|a| a.email));
        match self.deps.private.password_reset(password).await {
            Ok(()) => ("private", Ok(email)),
            Err(e @ (LauncherError::UnknownPeer | LauncherError::NoNetwork)) => {
                tracing::info!(
                    code = e.code(),
                    "gateway private không nhận ra máy, chuyển sang khoá của máy"
                );
                ("key", self.reset_with_key(email.as_deref(), password).await.map(Some))
            }
            Err(e) => ("private", Err(e)),
        }
    }

    async fn reset_with_key(&self, email: Option<&str>, password: &Secret) -> Result<String, LauncherError> {
        let store = &self.deps.store;
        let mut entries = store.entries().map_err(|_| LauncherError::NoRecoveryKey)?;
        let email = match email {
            Some(e) => e.to_string(),
            None => match entries.emails().as_slice() {
                [only] => only.clone(),
                _ => return Err(LauncherError::NoRecoveryKey),
            },
        };
        let key = entries.get(&email).ok_or(LauncherError::NoRecoveryKey)?;
        match self.deps.onboard.password_reset(&email, &store.device_id(), key, password).await {
            Ok(()) => Ok(email),
            Err(LauncherError::InvalidKey) => {
                entries.remove(&email);
                if let Err(e) = store.save_entries(&entries) {
                    tracing::warn!(code = e.code(), "không xoá được khoá hết hiệu lực");
                }
                Err(LauncherError::InvalidKey)
            }
            Err(e) => Err(e),
        }
    }

    pub async fn pending_list(&self) -> Result<Vec<PendingAccount>, LauncherError> {
        self.deps.onboard.pending().await
    }

    pub async fn pending_approve(&self, user_id: &str, origin: ApproveOrigin) -> Result<(), LauncherError> {
        tracing::info!(user_id, ?origin, "duyệt tài khoản");
        let result = self.deps.onboard.approve(user_id).await;
        let approved = matches!(result, Ok(()) | Err(LauncherError::ApproveNotPending));
        if approved && origin == ApproveOrigin::Auto {
            self.send(Command::Approved);
        }
        result
    }
}

pub fn spawn(deps: Deps) -> (mpsc::UnboundedSender<Command>, watch::Receiver<Snapshot>) {
    let approve_menu = deps.features.approve_pending();
    let (snap_tx, snap_rx) = watch::channel(Snapshot::new(&AppState::Starting, approve_menu, None));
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
        login_after: None,
        pending_email: None,
        account: None,
        tx: cmd_tx.clone(),
        enrolling: Arc::new(AtomicBool::new(false)),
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
        let mut poll_every = self.poll_interval();
        loop {
            let polling = poll_every.is_some();
            let deadline = self.up_started.filter(|_| self.up.is_some()).map(|t| t + LOGIN_TIMEOUT);
            let login_at = self.login_after.as_ref().map(|(at, _, _)| *at);
            tokio::select! {
                cmd = commands.recv() => match cmd {
                    Some(cmd) => self.handle(cmd).await,
                    None => break,
                },
                ev = next_up_event(&mut self.up) => self.on_up_event(ev).await,
                _ = sleep_until(next_poll), if polling => {
                    self.poll().await;
                    next_poll = Instant::now() + self.poll_interval().unwrap_or(POLL_INTERVAL);
                },
                _ = sleep_opt(deadline) => self.on_timeout(),
                _ = sleep_opt(self.retry_at) => {
                    self.retry_at = None;
                    self.start_up(None).await;
                },
                _ = sleep_opt(login_at) => {
                    if let Some((_, email, notice)) = self.login_after.take() {
                        self.start_up_with(Some(email).filter(|e| !e.is_empty()), notice).await;
                    }
                },
            }
            let every = self.poll_interval();
            if every != poll_every {
                poll_every = every;
                next_poll = Instant::now() + every.unwrap_or(POLL_INTERVAL);
            }
        }
        self.kill_up();
    }

    // While connected the launcher still asks NetBird, so a `netbird down` or an expired session from outside
    // the launcher does not leave the window saying "connected". Not during the hold after a password change:
    // the launcher itself just ran `down` there. Welcome polls too, so a `netbird up` from outside is picked up.
    fn poll_interval(&self) -> Option<Duration> {
        if self.up.is_some() || self.state == AppState::Connecting {
            Some(POLL_INTERVAL)
        } else if (matches!(self.state, AppState::Connected(_)) && self.login_after.is_none())
            || matches!(self.state, AppState::Welcome { .. })
        {
            Some(CONNECTED_POLL_INTERVAL)
        } else {
            None
        }
    }

    fn set(&mut self, state: AppState) {
        if state != self.state {
            tracing::info!(from = self.state.name(), to = state.name(), "đổi trạng thái");
        }
        let entering_connected =
            matches!(state, AppState::Connected(_)) && !matches!(self.state, AppState::Connected(_));
        self.state = state;
        if entering_connected {
            self.account = None;
            self.load_account();
        }
        let snap = Snapshot::new(&self.state, self.deps.features.approve_pending(), self.account.as_ref());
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
        self.login_after = None;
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
        self.start_up_with(email, None).await;
    }

    async fn start_up_with(&mut self, email: Option<String>, notice: Option<Notice>) {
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
                self.set(AppState::LoggingIn { login_url: None, email, notice });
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
                    self.login_after = None;
                    self.set(AppState::Welcome { notice: None });
                }
            }
            Command::RegisterDone { email } => {
                self.set(AppState::Register(RegisterStep::Done(email.clone())));
                self.login_after = Some((Instant::now() + AFTER_REGISTER_DELAY, email, None));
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
            Command::ResetOpen => match self.state {
                AppState::LoggingIn { .. } => {
                    tracing::info!("huỷ lần đăng nhập đang chờ để đặt lại mật khẩu");
                    self.kill_up();
                    self.set(AppState::Reset);
                }
                AppState::Welcome { .. }
                | AppState::Error(LauncherError::LoginFailed | LauncherError::LoginTimeout) => {
                    self.set(AppState::Reset)
                }
                _ => {}
            },
            Command::ResetCancel => {
                if self.state == AppState::Reset {
                    self.set(AppState::Welcome { notice: None });
                }
            }
            Command::PasswordChanged { email } => {
                let email = email.unwrap_or_default();
                if matches!(self.state, AppState::Connected(_))
                    && let Err(e) = self.deps.cli.down().await
                {
                    tracing::warn!(code = e.code(), "netbird down lỗi sau khi đổi mật khẩu");
                }
                self.kill_up();
                self.login_after =
                    Some((Instant::now() + AFTER_RESET_DELAY, email, Some(Notice::PasswordChanged)));
            }
            Command::Disconnect => {
                if !matches!(self.state, AppState::Connected(_)) {
                    return;
                }
                self.kill_up();
                self.login_after = None;
                match self.deps.cli.down().await {
                    Ok(()) => self.set(AppState::Welcome { notice: Some(Notice::Disconnected) }),
                    Err(e) => {
                        tracing::warn!(code = e.code(), "netbird down lỗi khi ngắt kết nối");
                        self.set(AppState::Error(e));
                    }
                }
            }
            Command::AccountLoaded(account) => {
                if matches!(self.state, AppState::Connected(_)) {
                    self.account = Some(account);
                    let state = self.state.clone();
                    self.set(state);
                }
            }
            Command::FeaturesChanged => {
                let state = self.state.clone();
                self.set(state);
            }
        }
    }

    // Reads `/me` and, for a local non-admin account without a key on this machine, enrols one.
    // Runs in the background; failures only reach the log and are retried on the next connect.
    fn load_account(&self) {
        if self.enrolling.swap(true, Ordering::SeqCst) {
            return;
        }
        let guard = BusyGuard(Arc::clone(&self.enrolling));
        let (private, store, tx) =
            (Arc::clone(&self.deps.private), Arc::clone(&self.deps.store), self.tx.clone());
        tokio::spawn(async move {
            let _guard = guard;
            let account = match private.me().await {
                Ok(a) => a,
                Err(e) => return tracing::warn!(code = e.code(), "không đọc được thông tin tài khoản"),
            };
            store.set_last_account(&account);
            let _ = tx.send(Command::AccountLoaded(account.clone()));
            if !account.can_reset {
                return;
            }
            let Ok(mut entries) = store.entries() else { return };
            if entries.get(&account.email).is_some() {
                return;
            }
            match private.enroll(&store.device_id()).await {
                Ok(key) => {
                    entries.put(&account.email, key);
                    match store.save_entries(&entries) {
                        Ok(()) => tracing::info!(email = %account.email, "đã đăng ký khoá khôi phục"),
                        Err(e) => tracing::warn!(code = e.code(), "không lưu được khoá khôi phục"),
                    }
                }
                Err(e) => tracing::warn!(code = e.code(), "đăng ký khoá khôi phục thất bại"),
            }
        });
    }

    async fn on_up_event(&mut self, ev: Option<UpEvent>) {
        match ev {
            Some(UpEvent::LoginUrl(url)) => {
                if let AppState::LoggingIn { email, notice, .. } = &self.state {
                    let (email, notice) = (email.clone(), *notice);
                    self.set(AppState::LoggingIn { login_url: Some(url), email, notice });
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
            _ if matches!(self.state, AppState::Welcome { .. }) => {}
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
