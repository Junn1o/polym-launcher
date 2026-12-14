use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use semver::Version;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

use super::download::{self, DownloadError, Job};
use super::manifest::parse_version;
use super::{
    Available, AvailableView, Decision, Offer, Phase, Progress, Target, UpdateConfig, UpdateDeps, UpdateView,
    decide, parse,
};
use crate::error::LauncherError;
use crate::flow::state::Snapshot;

enum Cmd {
    CheckNow(oneshot::Sender<Result<UpdateView, LauncherError>>),
    Install(oneshot::Sender<Result<(), LauncherError>>),
    Seen,
    Downloaded(Version, Result<PathBuf, DownloadError>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    First,
    Periodic,
    Manual,
}

#[derive(Clone)]
pub struct UpdateHandle {
    tx: mpsc::UnboundedSender<Cmd>,
    view: watch::Receiver<UpdateView>,
    required: Arc<AtomicBool>,
}

impl UpdateHandle {
    pub fn spawn(cfg: UpdateConfig, deps: UpdateDeps, net: watch::Receiver<Snapshot>) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let (view_tx, view) = watch::channel(UpdateView::new(&cfg.current, cfg.just_updated.clone()));
        let required = Arc::new(AtomicBool::new(false));
        prune_old(&cfg);
        let worker = Worker {
            cfg,
            deps,
            view: view_tx,
            required: required.clone(),
            tx: tx.clone(),
            available: None,
            downloading: None,
            ready: None,
            rejected: HashSet::new(),
            waiting: Vec::new(),
            first_done: false,
            next: Some(Instant::now()),
        };
        tokio::spawn(worker.run(rx, net));
        Self { tx, view, required }
    }

    pub fn view(&self) -> watch::Receiver<UpdateView> {
        self.view.clone()
    }

    pub async fn check_now(&self) -> Result<UpdateView, LauncherError> {
        let (reply, rx) = oneshot::channel();
        self.tx.send(Cmd::CheckNow(reply)).map_err(|_| LauncherError::ServerError)?;
        rx.await.map_err(|_| LauncherError::ServerError)?
    }

    pub async fn install(&self) -> Result<(), LauncherError> {
        let (reply, rx) = oneshot::channel();
        self.tx.send(Cmd::Install(reply)).map_err(|_| LauncherError::UpdateInstall)?;
        rx.await.map_err(|_| LauncherError::UpdateInstall)?
    }

    pub fn seen(&self) {
        let _ = self.tx.send(Cmd::Seen);
    }

    // research R8: commands that start new work refuse while a required update is pending.
    pub fn required(&self) -> bool {
        self.required.load(Ordering::Relaxed)
    }
}

// Drops downloads for versions that are not newer than the running one (left by an earlier update).
fn prune_old(cfg: &UpdateConfig) {
    let Ok(entries) = std::fs::read_dir(&cfg.dir) else { return };
    for e in entries.flatten() {
        let newer = e.file_name().to_str().and_then(parse_version).is_some_and(|v| v > cfg.current);
        if !newer {
            let _ = std::fs::remove_dir_all(e.path()).or_else(|_| std::fs::remove_file(e.path()));
        }
    }
}

fn now_rfc3339() -> Option<String> {
    OffsetDateTime::now_utc().format(&Rfc3339).ok()
}

struct Worker {
    cfg: UpdateConfig,
    deps: UpdateDeps,
    view: watch::Sender<UpdateView>,
    required: Arc<AtomicBool>,
    tx: mpsc::UnboundedSender<Cmd>,
    available: Option<Available>,
    downloading: Option<Version>,
    ready: Option<(Version, PathBuf)>,
    rejected: HashSet<Version>,
    waiting: Vec<oneshot::Sender<Result<(), LauncherError>>>,
    first_done: bool,
    next: Option<Instant>,
}

async fn sleep_until(at: Option<Instant>) {
    match at {
        Some(t) => tokio::time::sleep_until(t).await,
        None => std::future::pending().await,
    }
}

impl Worker {
    async fn run(mut self, mut rx: mpsc::UnboundedReceiver<Cmd>, mut net: watch::Receiver<Snapshot>) {
        let mut connected = net.borrow_and_update().connected.is_some();
        loop {
            let due = self.next.filter(|_| connected);
            tokio::select! {
                r = net.changed() => {
                    if r.is_err() { break }
                    let was = connected;
                    connected = net.borrow_and_update().connected.is_some();
                    if connected && !was {
                        self.start_download();
                    }
                }
                _ = sleep_until(due) => {
                    let kind = if self.first_done { Kind::Periodic } else { Kind::First };
                    let _ = self.check(kind).await;
                }
                cmd = rx.recv() => match cmd {
                    None => break,
                    Some(c) => self.handle(c).await,
                },
            }
        }
    }

    async fn handle(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::CheckNow(reply) => {
                let r = self.check(Kind::Manual).await;
                let _ = reply.send(r);
            }
            Cmd::Install(reply) => self.install(reply).await,
            Cmd::Seen => self.view.send_modify(|v| v.just_updated = None),
            Cmd::Downloaded(version, result) => self.downloaded(version, result).await,
        }
    }

    async fn check(&mut self, kind: Kind) -> Result<UpdateView, LauncherError> {
        let before = self.view.borrow().phase;
        if kind == Kind::Manual || self.available.is_none() {
            self.view.send_modify(|v| v.phase = Phase::Checking);
        }
        let manifest = match self.deps.source.manifest().await {
            Ok(bytes) => parse(&bytes).map_err(|e| {
                tracing::warn!(error = %e, "bỏ qua manifest cập nhật");
                LauncherError::ServerError
            }),
            Err(e) => {
                tracing::warn!(error = %e, "không đọc được manifest cập nhật");
                Err(e)
            }
        };
        let m = match manifest {
            Ok(m) => m,
            Err(e) => {
                self.next = Some(Instant::now() + self.cfg.retry);
                self.view.send_modify(|v| {
                    if v.phase == Phase::Checking {
                        v.phase = before;
                    }
                });
                return Err(e);
            }
        };
        self.first_done = true;
        self.next = Some(Instant::now() + self.cfg.period);
        let decision = decide(&self.cfg.current, &m, self.cfg.target);
        tracing::info!(current = %self.cfg.current, version = %m.version, min = %m.min_supported,
            result = ?std::mem::discriminant(&decision), "đã kiểm tra bản cập nhật");
        match decision {
            Decision::UpToDate | Decision::NoPackage => {
                if decision == Decision::NoPackage {
                    tracing::warn!(target = ?self.cfg.target, "manifest không có gói cho máy này");
                }
                self.available = None;
                self.required.store(false, Ordering::Relaxed);
                self.view.send_modify(|v| {
                    v.phase = Phase::UpToDate;
                    v.available = None;
                    v.prompt = false;
                    v.progress = None;
                    v.error = None;
                    v.disk_needed = None;
                    v.fedora_url = None;
                });
            }
            Decision::Optional(a) | Decision::Required(a) => {
                let required = self.cfg.current < m.min_supported;
                self.offer(a, required, kind);
            }
        }
        let checked = now_rfc3339();
        self.view.send_modify(|v| v.checked_at = checked);
        Ok(self.view.borrow().clone())
    }

    fn offer(&mut self, a: Available, required: bool, kind: Kind) {
        self.required.store(required, Ordering::Relaxed);
        let same = self.available.as_ref().is_some_and(|old| old.version == a.version);
        let ready = self.ready.as_ref().is_some_and(|(v, _)| *v == a.version);
        let fedora = match &a.offer {
            Offer::Fedora(u) => Some(u.to_string()),
            Offer::Windows(_) => None,
        };
        let view = AvailableView { version: a.version.to_string(), notes: a.notes.clone(), required };
        self.view.send_modify(|v| {
            v.prompt = kind != Kind::Periodic || (same && v.prompt);
            v.available = Some(view);
            v.fedora_url = fedora;
            if v.phase == Phase::Checking || !same {
                v.phase = if ready { Phase::Ready } else { Phase::Available };
                v.error = None;
                v.disk_needed = None;
            }
        });
        self.available = Some(a);
        self.start_download();
    }

    fn start_download(&mut self) {
        let Some(a) = &self.available else { return };
        let Offer::Windows(pkg) = &a.offer else { return };
        if self.cfg.target != Target::Windows
            || self.rejected.contains(&a.version)
            || self.downloading.as_ref() == Some(&a.version)
            || self.ready.as_ref().is_some_and(|(v, _)| *v == a.version)
        {
            return;
        }
        self.downloading = Some(a.version.clone());
        self.view.send_modify(|v| {
            v.phase = Phase::Downloading;
            v.error = None;
            v.disk_needed = None;
        });
        let (version, pkg) = (a.version.clone(), pkg.clone());
        let (dir, pubkey) = (self.cfg.dir.clone(), self.cfg.pubkey.clone());
        let (deps, tx, view) = (self.deps.clone(), self.tx.clone(), self.view.clone());
        tokio::spawn(async move {
            let progress = move |received: u64, total: u64| {
                view.send_modify(|v| {
                    v.phase = Phase::Downloading;
                    v.progress = Some(Progress { received, total });
                });
            };
            let name = version.to_string();
            let job = Job {
                dir: &dir,
                version: &name,
                package: &pkg,
                pubkey: &pubkey,
                source: &*deps.source,
                os: &*deps.os,
            };
            let result = download::run(job, &progress).await;
            let _ = tx.send(Cmd::Downloaded(version, result));
        });
    }

    async fn downloaded(&mut self, version: Version, result: Result<PathBuf, DownloadError>) {
        self.downloading = None;
        let current = self.available.as_ref().is_some_and(|a| a.version == version);
        match result {
            Ok(path) => {
                self.ready = Some((version, path));
                if current {
                    self.view.send_modify(|v| {
                        v.phase = Phase::Ready;
                        v.progress = None;
                    });
                    for reply in std::mem::take(&mut self.waiting) {
                        self.install(reply).await;
                    }
                }
            }
            Err(e) => {
                tracing::warn!(version = %version, error = ?e, "không tải được bản cập nhật");
                if e == DownloadError::Signature {
                    self.rejected.insert(version);
                } else {
                    let soon = Instant::now() + self.cfg.retry;
                    self.next = Some(self.next.map_or(soon, |n| n.min(soon)));
                }
                if current {
                    self.view.send_modify(|v| {
                        v.phase = Phase::Error;
                        v.progress = None;
                        v.error = Some(e.code());
                        v.disk_needed = match e {
                            DownloadError::DiskFull { needed } => Some(needed),
                            _ => None,
                        };
                    });
                }
                for reply in std::mem::take(&mut self.waiting) {
                    let _ = reply.send(Err(e.code()));
                }
            }
        }
    }

    async fn install(&mut self, reply: oneshot::Sender<Result<(), LauncherError>>) {
        let Some(a) = self.available.clone() else {
            let _ = reply.send(Err(LauncherError::UpdateInstall));
            return;
        };
        if self.cfg.target != Target::Windows {
            let _ = reply.send(Err(LauncherError::UpdateInstall));
            return;
        }
        if self.rejected.contains(&a.version) {
            let _ = reply.send(Err(LauncherError::UpdateSignature));
            return;
        }
        let path = match &self.ready {
            Some((v, p)) if *v == a.version => p.clone(),
            _ => {
                self.waiting.push(reply);
                self.start_download();
                return;
            }
        };
        self.view.send_modify(|v| {
            v.phase = Phase::Installing;
            v.error = None;
        });
        tracing::info!(from = %self.cfg.current, to = %a.version, "cài bản cập nhật");
        let result = self.deps.installer.install(&a.version, &path).await;
        if let Err(e) = result {
            tracing::warn!(error = %e, "không cài được bản cập nhật");
            self.view.send_modify(|v| {
                v.phase = Phase::Error;
                v.error = Some(LauncherError::UpdateInstall);
            });
            let _ = reply.send(Err(LauncherError::UpdateInstall));
            return;
        }
        let _ = reply.send(Ok(()));
    }
}

// research R8: while a required update is pending, receiving is off without touching the saved switch.
pub struct GatedReceive {
    inner: Arc<dyn crate::transfer::ReceiveSettings>,
    required: Arc<AtomicBool>,
}

impl UpdateHandle {
    pub fn gate(&self, inner: Arc<dyn crate::transfer::ReceiveSettings>) -> Arc<GatedReceive> {
        Arc::new(GatedReceive { inner, required: self.required.clone() })
    }
}

impl crate::transfer::ReceiveSettings for GatedReceive {
    fn receive_files(&self) -> bool {
        self.inner.receive_files() && !self.required.load(Ordering::Relaxed)
    }

    fn set_receive_files(&self, on: bool) {
        self.inner.set_receive_files(on);
    }

    fn receive_root(&self) -> PathBuf {
        self.inner.receive_root()
    }

    fn set_receive_dir(&self, dir: Option<PathBuf>) {
        self.inner.set_receive_dir(dir);
    }

    fn invite_dismissed(&self) -> bool {
        self.inner.invite_dismissed()
    }

    fn dismiss_invite(&self) {
        self.inner.dismiss_invite();
    }
}
