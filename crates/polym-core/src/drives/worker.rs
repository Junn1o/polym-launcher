use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, sleep_until};

use crate::drives::errors::from_win32;
use crate::drives::reconcile::{Action, decide, is_ours};
use crate::drives::{
    DriveConfig, DriveError, DriveKind, DriveOs, DriveState, DriveStatus, DrivesSnapshot, LetterState,
    SMB_USER, ServerView, is_valid_letter,
};
use crate::error::LauncherError;
use crate::flow::state::Snapshot;
use crate::private::{Private, SmbCredential};
use crate::secret::Secret;

// research.md R7: retried only while the server does not answer, 30 s in total (FR-017).
pub const RETRY_DELAYS: [Duration; 4] =
    [Duration::from_secs(2), Duration::from_secs(4), Duration::from_secs(8), Duration::from_secs(16)];

pub const OFFLINE_GRACE: Duration = Duration::from_secs(10);

pub struct DrivesDeps {
    pub os: Arc<dyn DriveOs>,
    pub config: Arc<dyn DriveConfig>,
    pub private: Arc<dyn Private>,
    pub retry_delays: Vec<Duration>,
    // None: never drop drives while offline.
    pub offline_grace: Option<Duration>,
}

enum Cmd {
    Reconnect(Option<DriveKind>),
    ChangeLetter(DriveKind, char, oneshot::Sender<Result<(), LauncherError>>),
    ClearConflict,
}

#[derive(Clone)]
pub struct DrivesHandle {
    tx: mpsc::UnboundedSender<Cmd>,
    rx: watch::Receiver<DrivesSnapshot>,
    os: Arc<dyn DriveOs>,
    config: Arc<dyn DriveConfig>,
}

impl DrivesHandle {
    // Watches the supervisor's snapshots and keeps the three drives right while connected.
    pub fn start(deps: DrivesDeps, net: watch::Receiver<Snapshot>) -> Self {
        let (os, config) = (Arc::clone(&deps.os), Arc::clone(&deps.config));
        let statuses = DriveKind::ALL.map(|kind| DriveStatus {
            kind,
            letter: config.letters().get(kind),
            state: DriveState::Waiting,
            error: None,
        });
        let (snap_tx, rx) =
            watch::channel(DrivesSnapshot { drives: statuses.to_vec(), server: None, busy: false });
        let (tx, cmd_rx) = mpsc::unbounded_channel();
        let worker = Worker { deps, out: snap_tx, statuses, server: None, connected: false, busy: false };
        tokio::spawn(worker.run(net, cmd_rx));
        Self { tx, rx, os, config }
    }

    pub fn subscribe(&self) -> watch::Receiver<DrivesSnapshot> {
        self.rx.clone()
    }

    pub fn snapshot(&self) -> DrivesSnapshot {
        self.rx.borrow().clone()
    }

    pub fn reconnect(&self, kind: Option<DriveKind>) {
        let _ = self.tx.send(Cmd::Reconnect(kind));
    }

    pub async fn change_letter(&self, kind: DriveKind, letter: char) -> Result<(), LauncherError> {
        let (reply, rx) = oneshot::channel();
        self.tx.send(Cmd::ChangeLetter(kind, letter, reply)).map_err(|_| LauncherError::Busy)?;
        rx.await.map_err(|_| LauncherError::Busy)?
    }

    pub fn clear_conflict(&self) {
        let _ = self.tx.send(Cmd::ClearConflict);
    }

    // Free letters the user may pick, without the three already configured.
    pub fn free_letters(&self) -> Vec<char> {
        let letters = self.config.letters();
        self.os.free_letters().into_iter().filter(|c| !letters.contains(*c)).collect()
    }
}

struct Worker {
    deps: DrivesDeps,
    out: watch::Sender<DrivesSnapshot>,
    statuses: [DriveStatus; 3],
    server: Option<ServerView>,
    connected: bool,
    busy: bool,
}

fn is_connected(s: &Snapshot) -> bool {
    s.state == "Connected"
}

impl Worker {
    async fn run(mut self, mut net: watch::Receiver<Snapshot>, mut cmds: mpsc::UnboundedReceiver<Cmd>) {
        let mut drop_at = None;
        let now = is_connected(&net.borrow_and_update());
        self.on_net(now).await;
        if !now {
            drop_at = self.deps.offline_grace.map(|g| Instant::now() + g);
        }
        loop {
            tokio::select! {
                changed = net.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let was = self.connected;
                    let now = is_connected(&net.borrow_and_update());
                    self.on_net(now).await;
                    if now {
                        drop_at = None;
                    } else if was {
                        drop_at = self.deps.offline_grace.map(|g| Instant::now() + g);
                    }
                }
                Some(cmd) = cmds.recv() => self.on_cmd(cmd).await,
                _ = sleep_until(drop_at.unwrap_or_else(Instant::now)), if drop_at.is_some() => {
                    drop_at = None;
                    self.drop_ours().await;
                }
            }
        }
    }

    async fn on_net(&mut self, connected: bool) {
        if connected && !self.connected {
            self.connected = true;
            self.pass(None).await;
        } else if !connected && self.connected {
            self.connected = false;
            for kind in DriveKind::ALL {
                self.set(kind, DriveState::Waiting, None);
            }
            self.publish();
        }
    }

    // Dead drives hang Explorer, and a fresh mapping on reconnect logs in with the current password.
    // Never forced: a drive with open files stays until the network is back.
    async fn drop_ours(&mut self) {
        let Some(ip) = self.deps.config.server_ip() else { return };
        tracing::info!("mất mạng quá lâu: tạm gỡ ổ");
        let letters = self.deps.config.letters();
        for kind in DriveKind::ALL {
            let letter = letters.get(kind);
            let result = self
                .os(move |os| os.remote(letter).filter(|r| is_ours(r, &[ip])).map(|_| os.unmap(letter)))
                .await;
            match result {
                Some(Ok(())) => tracing::info!(drive = ?kind, %letter, "mất mạng: đã tạm gỡ ổ"),
                Some(Err(code)) => {
                    tracing::warn!(drive = ?kind, %letter, win32 = code, "mất mạng: giữ ổ vì không gỡ được")
                }
                None => {}
            }
        }
    }

    async fn on_cmd(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Reconnect(kind) => {
                if self.connected {
                    self.pass(kind).await;
                }
            }
            Cmd::ChangeLetter(kind, letter, reply) => {
                let result = self.change_letter(kind, letter).await;
                let changed = result.is_ok();
                let _ = reply.send(result);
                if changed {
                    let state = if self.connected { DriveState::Connecting } else { DriveState::Waiting };
                    self.set(kind, state, None);
                    self.publish();
                    if self.connected {
                        self.pass(Some(kind)).await;
                    }
                }
            }
            Cmd::ClearConflict => {
                if !self.connected {
                    return;
                }
                let ip = self.deps.config.server_ip();
                if let Some(ip) = ip {
                    tracing::info!(%ip, "gỡ các kết nối cũ tới máy chủ ổ mạng");
                    if let Err(code) = self.os(move |os| os.unmap_server(ip)).await {
                        tracing::warn!(win32 = code, "không gỡ hết kết nối cũ");
                    }
                }
                self.pass(None).await;
            }
        }
    }

    fn set(&mut self, kind: DriveKind, state: DriveState, error: Option<DriveError>) {
        let s = &mut self.statuses[DriveKind::ALL.iter().position(|k| *k == kind).unwrap()];
        s.state = state;
        s.error = error;
    }

    fn publish(&self) {
        let letters = self.deps.config.letters();
        let drives =
            self.statuses.iter().map(|s| DriveStatus { letter: letters.get(s.kind), ..s.clone() }).collect();
        self.out.send_replace(DrivesSnapshot { drives, server: self.server.clone(), busy: self.busy });
    }

    async fn os<T: Send + 'static>(&self, f: impl FnOnce(&dyn DriveOs) -> T + Send + 'static) -> T {
        let os = Arc::clone(&self.deps.os);
        tokio::task::spawn_blocking(move || f(os.as_ref())).await.expect("lời gọi ổ mạng bị lỗi")
    }

    // FR-022, FR-023: only a free letter, and the old drive is removed without forcing open files.
    async fn change_letter(&mut self, kind: DriveKind, letter: char) -> Result<(), LauncherError> {
        let letter = letter.to_ascii_uppercase();
        let letters = self.deps.config.letters();
        let free = self.os(|os| os.free_letters()).await;
        if !is_valid_letter(letter) || letters.contains(letter) || !free.contains(&letter) {
            return Err(LauncherError::DriveLetterTaken);
        }
        let old = letters.get(kind);
        let ips: Vec<Ipv4Addr> = self.deps.config.server_ip().into_iter().collect();
        if let LetterState::Network { remote, .. } = self.os(move |os| os.letter_state(old)).await
            && is_ours(&remote, &ips)
        {
            if let Err(code) = self.os(move |os| os.unmap(old)).await {
                let e = from_win32(code);
                tracing::warn!(drive = ?kind, %old, code = e.code.code(), win32 = code, "không gỡ được ổ cũ");
                return Err(e.code);
            }
        }
        tracing::info!(drive = ?kind, %old, new = %letter, "đổi ký tự ổ");
        self.deps.config.set_letter(kind, letter);
        Ok(())
    }

    async fn pass(&mut self, only: Option<DriveKind>) {
        let kinds: Vec<DriveKind> = only.map_or_else(|| DriveKind::ALL.to_vec(), |k| vec![k]);
        if self.os(|os| os.is_elevated()).await {
            tracing::warn!("launcher chạy bằng quyền quản trị, không gắn ổ");
            for kind in &kinds {
                self.set(*kind, DriveState::Error, Some(DriveError::new(LauncherError::DriveElevated)));
            }
            return self.publish();
        }
        for kind in &kinds {
            self.set(*kind, DriveState::Connecting, None);
        }
        self.busy = true;
        self.publish();

        let old_ip = self.deps.config.server_ip();
        let (cred, fetch_error) = match self.deps.private.smb_credential().await {
            Ok(c) => (Some(c), None),
            Err(e) => {
                tracing::warn!(code = e.code(), "không lấy được thông tin đăng nhập ổ mạng");
                (None, Some(e))
            }
        };
        let Some(ip) = cred.as_ref().map(|c| c.ip).or(old_ip) else {
            let e = DriveError::new(fetch_error.unwrap_or(LauncherError::SmbUnreachable));
            for kind in &kinds {
                self.set(*kind, DriveState::Error, Some(e));
            }
            self.busy = false;
            return self.publish();
        };
        let mut cred = cred;
        if let Some(c) = &cred {
            self.apply_credential(c, old_ip).await;
        }

        // FR-003: a refused password is fetched again once per pass; FR-017: an unreachable server is
        // waited for once per pass, so the next drives fail fast instead of waiting again.
        let (mut refetched, mut gave_up) = (false, false);
        for kind in kinds {
            let mut attempt = 0;
            let result = loop {
                let user = cred.as_ref().map_or_else(|| SMB_USER.to_string(), |c| c.user.clone());
                let password = cred.as_ref().map(|c| c.password.expose().to_string());
                match self.ensure(kind, ip, old_ip, &user, password.as_deref()).await {
                    Err(e) if e.code == LauncherError::SmbAuth && !refetched => {
                        refetched = true;
                        match self.deps.private.smb_credential().await {
                            Ok(c) => {
                                self.apply_credential(&c, old_ip).await;
                                cred = Some(c);
                            }
                            Err(fe) => {
                                tracing::warn!(
                                    code = fe.code(),
                                    "không lấy lại được thông tin đăng nhập ổ mạng"
                                );
                                break Err(e);
                            }
                        }
                    }
                    // Open files on a drive that is only briefly unreachable (a relay/P2P switch) clear up once
                    // Windows reconnects it, so they are waited for like a silent server before DRIVE_IN_USE.
                    Err(e)
                        if ((e.code == LauncherError::SmbUnreachable && !gave_up)
                            || e.code == LauncherError::DriveInUse)
                            && attempt < self.deps.retry_delays.len() =>
                    {
                        tokio::time::sleep(self.deps.retry_delays[attempt]).await;
                        attempt += 1;
                    }
                    Err(e) => {
                        gave_up |= e.code == LauncherError::SmbUnreachable;
                        break Err(e);
                    }
                    Ok(()) => break Ok(()),
                }
            };
            match result {
                Ok(()) => self.set(kind, DriveState::Connected, None),
                Err(e) => self.set(kind, DriveState::Error, Some(e)),
            }
            self.publish();
        }
        self.busy = false;
        self.publish();
    }

    // Saves the credential under the server IP and moves what the launcher owns when that IP changed.
    async fn apply_credential(&mut self, c: &SmbCredential, old_ip: Option<Ipv4Addr>) {
        let (ip, user, pw) = (c.ip, c.user.clone(), c.password.expose().to_string());
        if let Some(old) = old_ip.filter(|o| *o != ip) {
            tracing::info!(%old, new = %ip, "máy chủ ổ mạng đổi địa chỉ");
            self.os(move |os| {
                if let Err(code) = os.delete_credential(old) {
                    tracing::warn!(win32 = code, "không xoá được thông tin đăng nhập cũ");
                }
                for kind in DriveKind::ALL {
                    os.clear_label(old, kind.share());
                }
            })
            .await;
        }
        if let Err(code) = self.os(move |os| os.save_credential(ip, &user, &Secret::new(pw))).await {
            tracing::warn!(win32 = code, "không lưu được thông tin đăng nhập ổ mạng");
        }
        if let Err(code) = self.os(move |os| os.set_zone(ip)).await {
            tracing::warn!(win32 = code, "không thêm được máy chủ ổ mạng vào vùng Intranet");
        }
        self.deps.config.set_server_ip(ip);
        self.server = Some(ServerView { host: c.host.clone(), ip: ip.to_string() });
    }

    async fn ensure(
        &self,
        kind: DriveKind,
        ip: Ipv4Addr,
        old_ip: Option<Ipv4Addr>,
        user: &str,
        password: Option<&str>,
    ) -> Result<(), DriveError> {
        let letter = self.deps.config.letters().get(kind);
        let state = self.os(move |os| os.letter_state(letter)).await;
        let action = decide(kind, ip, old_ip, &state);
        let (unc, user, pw) = (kind.unc(ip), user.to_string(), password.map(str::to_string));
        let result = match action {
            Action::Keep => Ok(()),
            Action::Taken => Err(DriveError::new(LauncherError::DriveLetterTaken)),
            Action::Map | Action::Remap => {
                let remap = action == Action::Remap;
                self.os(move |os| {
                    if remap {
                        os.unmap(letter)?;
                    }
                    os.map(letter, &unc, &user, pw.map(Secret::new).as_ref())
                })
                .await
                .map_err(from_win32)
            }
        };
        match &result {
            Ok(()) => {
                tracing::info!(drive = ?kind, %letter, ?action, "ổ mạng đã sẵn sàng");
                if action != Action::Keep {
                    self.os(move |os| os.set_label(ip, kind.share(), kind.label())).await;
                }
            }
            Err(e) => {
                tracing::warn!(drive = ?kind, %letter, ?action, code = e.code.code(), win32 = ?e.win32, "không gắn được ổ mạng")
            }
        }
        result
    }
}
