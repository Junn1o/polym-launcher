use std::collections::VecDeque;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::net::TcpListener;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

use super::inbox::{self, Batch, MetaFrom, Saved, Sent};
use super::names::safe_name;
use super::net::{Cidr, NETBIRD_RANGE};
use super::store::{History, HistoryEntry, Store};
use super::{
    Direction, Directory, FileEntry, FileState, FileView, InboxSender, InboxView, Notify, OfferView,
    PeerEntry, PeerRef, ReceiveOs, ReceiveSettings, State, Transfer, TransferId, TransferView, TransfersView,
    UserEntry, Via, display, now_secs,
};
use crate::drives::{DriveKind, DriveState, DrivesSnapshot};
use crate::error::LauncherError;
use crate::features::SharedFeatures;
use crate::flow::state::Snapshot;
use crate::recovery::AccountInfo;

pub struct TransferConfig {
    // False on Fedora: nothing listens, nothing is reported, the UI hides the feature.
    pub supported: bool,
    pub port: u16,
    // Port of other machines; differs from `port` only in tests that run two machines on one host.
    pub peer_port: u16,
    pub range: Cidr,
    pub offer_timeout: Duration,
    pub reconnect_window: Duration,
    pub idle_window: Duration,
    pub presence_every: Duration,
    pub directory_ttl: Duration,
    pub keep_interrupted: Duration,
    pub max_offers: usize,
    pub tick: Duration,
    pub inbox_every: Duration,
    // Every file operation on the share runs off the async threads and gives up after this.
    pub fs_timeout: Duration,
    // Tests: the share folder to use while the share drive is Connected, instead of `<letter>:\`.
    pub share_override: Option<PathBuf>,
}

impl Default for TransferConfig {
    fn default() -> Self {
        Self {
            supported: true,
            port: super::PORT,
            peer_port: super::PORT,
            range: NETBIRD_RANGE,
            offer_timeout: Duration::from_secs(60),
            reconnect_window: Duration::from_secs(300),
            idle_window: Duration::from_secs(300),
            presence_every: Duration::from_secs(30),
            directory_ttl: Duration::from_secs(30),
            keep_interrupted: Duration::from_secs(24 * 3600),
            max_offers: 8,
            tick: Duration::from_secs(5),
            inbox_every: Duration::from_secs(300),
            fs_timeout: Duration::from_secs(10),
            share_override: None,
        }
    }
}

pub struct TransferDeps {
    pub os: Arc<dyn ReceiveOs>,
    pub directory: Arc<dyn Directory>,
    pub settings: Arc<dyn ReceiveSettings>,
    pub notify: Arc<dyn Notify>,
    pub features: Arc<SharedFeatures>,
    pub state_dir: PathBuf,
    pub config: TransferConfig,
}

pub(crate) struct Pending {
    pub view: OfferView,
    pub reply: Option<oneshot::Sender<bool>>,
}

// Bytes moved over the last 5 seconds, for speed and time left.
#[derive(Default)]
pub(crate) struct Meter {
    samples: VecDeque<(Instant, u64)>,
}

impl Meter {
    pub fn record(&mut self, done: u64) {
        let now = Instant::now();
        self.samples.push_back((now, done));
        while self.samples.len() > 2 && now.duration_since(self.samples[0].0) > Duration::from_secs(5) {
            self.samples.pop_front();
        }
    }

    pub fn rate(&self) -> u64 {
        let (Some(a), Some(b)) = (self.samples.front(), self.samples.back()) else { return 0 };
        let secs = b.0.duration_since(a.0).as_secs_f64();
        if secs < 0.2 { 0 } else { (b.1.saturating_sub(a.1) as f64 / secs) as u64 }
    }

    pub fn reset(&mut self) {
        self.samples.clear();
    }
}

pub(crate) struct Live {
    pub t: Transfer,
    pub meter: Meter,
    pub cancel: Arc<AtomicBool>,
    // Generation of the PUT allowed to append; a newer PUT supersedes a stalled one.
    pub writer: Arc<tokio::sync::Mutex<u64>>,
    pub last_data: Instant,
    pub dismissed: bool,
}

impl Live {
    pub fn new(t: Transfer) -> Self {
        Self {
            t,
            meter: Meter::default(),
            cancel: Arc::new(AtomicBool::new(false)),
            writer: Arc::default(),
            last_data: Instant::now(),
            dismissed: false,
        }
    }
}

struct Listening {
    ip: IpAddr,
    addr: SocketAddr,
    task: JoinHandle<()>,
}

#[derive(Default)]
pub(crate) struct Inner {
    pub ip: Option<IpAddr>,
    pub offers: Vec<Pending>,
    pub transfers: Vec<Live>,
    pub next_offer: u64,
    pub peers: Option<(Instant, Vec<PeerEntry>)>,
    listening: Option<Listening>,
    last_progress: Option<Instant>,
    pub me: Option<AccountInfo>,
    pub my_peer: String,
    pub share: Option<PathBuf>,
    pub batches: Vec<Batch>,
    pub inbox_hidden: bool,
    inbox_notified: usize,
    inbox_scanned: Option<Instant>,
}

impl Inner {
    pub fn live(&mut self, id: &str) -> Option<&mut Live> {
        self.transfers.iter_mut().find(|l| l.t.id == id)
    }
}

pub(crate) struct Shared {
    pub deps: TransferDeps,
    pub store: Store,
    pub history: History,
    pub inner: Mutex<Inner>,
    view: watch::Sender<TransfersView>,
    reconcile_lock: tokio::sync::Mutex<()>,
}

impl Shared {
    pub fn cfg(&self) -> &TransferConfig {
        &self.deps.config
    }

    pub fn publish(&self) {
        let v = self.build_view();
        self.inner.lock().unwrap().last_progress = Some(Instant::now());
        self.view.send_replace(v);
    }

    // Progress during a transfer: at most four views a second.
    pub fn progress(&self) {
        let due = self
            .inner
            .lock()
            .unwrap()
            .last_progress
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(250));
        if due {
            self.publish();
        }
    }

    fn build_view(&self) -> TransfersView {
        let inner = self.inner.lock().unwrap();
        let settings = &self.deps.settings;
        TransfersView {
            supported: self.cfg().supported,
            receiving: inner.listening.is_some(),
            receive_dir: settings.receive_root(),
            invite: self.cfg().supported && !settings.receive_files() && !settings.invite_dismissed(),
            offers: inner.offers.iter().map(|p| p.view.clone()).collect(),
            active: inner.transfers.iter().filter(|l| !l.dismissed).map(view_of).collect(),
            inbox: inbox_view(&inner.batches, inner.inbox_hidden),
        }
    }

    // Saves an unfinished transfer, or forgets the record of one that ended.
    pub fn persist(&self, t: &Transfer) {
        let res = if t.state.is_final() {
            if let Some(e) = HistoryEntry::of(t) {
                self.history.push(e, now_secs());
            }
            self.store.remove(&t.id);
            Ok(())
        } else {
            self.store.save(t)
        };
        if let Err(e) = res {
            tracing::warn!(error = %e, "không ghi được trạng thái lần gửi file");
        }
    }

    pub fn update(&self, id: &str, f: impl FnOnce(&mut Live)) -> Option<Transfer> {
        let t = {
            let mut inner = self.inner.lock().unwrap();
            let live = inner.live(id)?;
            f(live);
            live.t.touch();
            live.t.clone()
        };
        self.persist(&t);
        self.publish();
        Some(t)
    }

    pub fn add(&self, t: Transfer) {
        self.persist(&t);
        let mut inner = self.inner.lock().unwrap();
        let old = inner.transfers.iter().position(|l| l.t.id == t.id).map(|i| inner.transfers.remove(i));
        let mut live = Live::new(t);
        // A resumed receive keeps its writer so a PUT still running from before cannot append alongside the new one.
        if let Some(old) = old {
            live.writer = old.writer;
        }
        inner.transfers.insert(0, live);
        drop(inner);
        self.publish();
    }

    // The online peers, from cache when fresh; `refresh` forces one new request.
    pub async fn peers(&self, refresh: bool) -> Result<Vec<PeerEntry>, LauncherError> {
        if !refresh {
            let inner = self.inner.lock().unwrap();
            if let Some((at, peers)) = &inner.peers
                && at.elapsed() < self.cfg().directory_ttl
            {
                return Ok(peers.clone());
            }
        }
        let peers = self.deps.directory.peers().await?;
        self.inner.lock().unwrap().peers = Some((Instant::now(), peers.clone()));
        Ok(peers)
    }

    pub async fn peer_by_ip(&self, ip: IpAddr) -> Option<PeerEntry> {
        let ip = ip.to_string();
        let find = |peers: Vec<PeerEntry>| peers.into_iter().find(|p| p.ip == ip);
        if let Some(p) = self.peers(false).await.ok().and_then(find) {
            return Some(p);
        }
        self.peers(true).await.ok().and_then(find)
    }

    fn wanted(&self) -> Option<IpAddr> {
        let on =
            self.cfg().supported && self.deps.features.get().send_file && self.deps.settings.receive_files();
        if on { self.inner.lock().unwrap().ip } else { None }
    }

    // Opens or closes the receiver to match the settings, the connection and the feature flag.
    pub async fn reconcile(self: &Arc<Self>) -> Result<(), LauncherError> {
        let _guard = self.reconcile_lock.lock().await;
        let want = self.wanted();
        let current = self.inner.lock().unwrap().listening.as_ref().map(|l| l.ip);
        if want == current {
            return Ok(());
        }
        let old = self.inner.lock().unwrap().listening.take();
        if let Some(old) = old {
            old.task.abort();
            // Waiting for the aborted task drops the socket now, so the port is closed when this returns.
            let _ = old.task.await;
        }
        let result = match want {
            Some(ip) => match TcpListener::bind((ip, self.cfg().port)).await {
                Ok(listener) => {
                    let addr = listener.local_addr().map_err(|_| LauncherError::P2pPortBusy)?;
                    let task = tokio::spawn(super::server::accept_loop(Arc::clone(self), listener));
                    self.inner.lock().unwrap().listening = Some(Listening { ip, addr, task });
                    tracing::info!(target: "polym_core::transfer", "bắt đầu nhận file");
                    Ok(())
                }
                Err(e) => {
                    tracing::warn!(target: "polym_core::transfer", error = %e, "không mở được cổng nhận file");
                    Err(LauncherError::P2pPortBusy)
                }
            },
            None => Ok(()),
        };
        let on = self.inner.lock().unwrap().listening.is_some();
        if on != current.is_some() {
            self.deps.notify.receiving(on);
            if let Err(e) = self.deps.directory.presence(on).await {
                tracing::warn!(target: "polym_core::transfer", code = e.code(), "không báo được trạng thái nhận file");
            }
        }
        self.publish();
        result
    }

    fn local_addr(&self) -> Option<SocketAddr> {
        self.inner.lock().unwrap().listening.as_ref().map(|l| l.addr)
    }

    // Receivers that heard nothing for `idle_window`, and records older than `keep_interrupted`.
    fn sweep(&self) {
        let idle = self.cfg().idle_window;
        let keep = self.cfg().keep_interrupted.as_secs();
        let mut changed = Vec::new();
        let mut dropped = Vec::new();
        {
            let mut inner = self.inner.lock().unwrap();
            for l in inner.transfers.iter_mut() {
                if l.t.direction == Direction::Receive
                    && matches!(l.t.state, State::Receiving | State::Reconnecting)
                    && l.last_data.elapsed() >= idle
                {
                    l.t.state = State::Interrupted;
                    l.t.error = Some(LauncherError::P2pInterrupted);
                    l.t.touch();
                    changed.push(l.t.clone());
                }
            }
            let now = now_secs();
            inner.transfers.retain(|l| {
                let old = l.t.state == State::Interrupted && now.saturating_sub(l.t.updated_at) >= keep;
                if old {
                    dropped.push(l.t.clone());
                }
                !old
            });
        }
        for t in &changed {
            self.persist(t);
        }
        for t in &dropped {
            if let Some(e) = HistoryEntry::of(t) {
                self.history.push(e, now_secs());
            }
            self.store.remove(&t.id);
            super::server::remove_partial(t);
        }
        if !changed.is_empty() || !dropped.is_empty() {
            self.publish();
        }
    }
}

fn view_of(l: &Live) -> TransferView {
    let t = &l.t;
    let total = t.total();
    let done = t.done();
    let active = matches!(t.state, State::Sending | State::Receiving | State::Copying);
    let rate = if active { l.meter.rate() } else { 0 };
    let folder =
        t.files.iter().find_map(|f| f.saved_as.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf())));
    TransferView {
        id: t.id.clone(),
        direction: t.direction,
        via: t.via,
        user_name: t.peer.user_name.clone(),
        peer_name: t.peer.peer_name.clone(),
        state: t.state,
        error: t.error,
        files: t
            .files
            .iter()
            .map(|f| FileView {
                name: f.name.clone(),
                size: f.size,
                done: if f.state == FileState::Done { f.size } else { f.done_bytes },
                state: f.state,
                error: f.error,
                saved_as: f.saved_as.clone(),
            })
            .collect(),
        total,
        done,
        rate,
        eta: (rate > 0).then(|| total.saturating_sub(done) / rate),
        folder,
    }
}

#[derive(Clone)]
pub struct TransferHandle {
    shared: Arc<Shared>,
}

impl TransferHandle {
    pub fn spawn(
        deps: TransferDeps,
        net: watch::Receiver<Snapshot>,
        drives: watch::Receiver<DrivesSnapshot>,
    ) -> Self {
        let store = Store::new(deps.state_dir.clone());
        let history = History::load(deps.state_dir.join("history.json"));
        let mut inner = Inner {
            ip: connected_ip(&net.borrow()),
            me: net.borrow().account.clone(),
            share: if deps.config.supported { share_root(&deps.config, &drives.borrow()) } else { None },
            ..Inner::default()
        };
        // Anything on disk is a transfer the launcher closed in the middle of.
        for mut t in store.load_all() {
            if !t.state.is_final() && t.state != State::Interrupted {
                t.state = State::Interrupted;
                t.error = Some(LauncherError::P2pInterrupted);
            }
            if t.direction == Direction::Receive {
                for i in 0..t.files.len() {
                    t.files[i].done_bytes = super::server::have(&t, i);
                }
            }
            inner.transfers.push(Live::new(t));
        }
        inner.transfers.sort_by_key(|a| std::cmp::Reverse(a.t.updated_at));
        let (view, _) = watch::channel(TransfersView::default());
        let shared = Arc::new(Shared {
            deps,
            store,
            history,
            inner: Mutex::new(inner),
            view,
            reconcile_lock: Default::default(),
        });
        shared.sweep();
        shared.publish();
        tokio::spawn(run(Arc::clone(&shared), net, drives));
        Self { shared }
    }

    pub fn history(&self) -> Vec<HistoryEntry> {
        self.shared.history.list()
    }

    pub fn subscribe(&self) -> watch::Receiver<TransfersView> {
        self.shared.view.subscribe()
    }

    pub fn local_addr(&self) -> Option<SocketAddr> {
        self.shared.local_addr()
    }

    pub async fn set_receiving(&self, on: bool) -> Result<(), LauncherError> {
        self.shared.deps.settings.set_receive_files(on);
        let r = self.shared.reconcile().await;
        if r.is_err() {
            self.shared.deps.settings.set_receive_files(false);
            let _ = self.shared.reconcile().await;
        }
        self.shared.publish();
        r
    }

    pub fn set_receive_dir(&self, dir: Option<PathBuf>) {
        self.shared.deps.settings.set_receive_dir(dir);
        self.shared.publish();
    }

    pub fn dismiss_invite(&self) {
        self.shared.deps.settings.dismiss_invite();
        self.shared.publish();
    }

    pub async fn directory(&self) -> Result<super::DirectoryView, LauncherError> {
        let peers = self.shared.peers(true).await?;
        // People with no machine online can still be reached through the mailbox.
        let others: Vec<UserEntry> = match self.shared.deps.directory.users().await {
            Ok(users) => {
                users.into_iter().filter(|u| !peers.iter().any(|p| p.user_id == u.user_id)).collect()
            }
            Err(e) => {
                tracing::warn!(target: "polym_core::transfer", code = e.code(), "không tải được danh sách người dùng");
                Vec::new()
            }
        };
        let share_ready = self.shared.inner.lock().unwrap().share.is_some();
        Ok(super::DirectoryView { peers, others, share_ready })
    }

    pub async fn send_inbox(&self, user_id: &str, paths: Vec<PathBuf>) -> Result<TransferId, LauncherError> {
        send_inbox(&self.shared, user_id, paths).await
    }

    // The same files, to the mailbox of the person a direct send could not reach.
    pub async fn to_inbox(&self, id: &str) -> Result<TransferId, LauncherError> {
        let (user_id, paths) = {
            let mut inner = self.shared.inner.lock().unwrap();
            let l = inner.live(id).ok_or(LauncherError::InboxNotReady)?;
            (l.t.peer.user_id.clone(), l.t.files.iter().filter_map(|f| f.path.clone()).collect::<Vec<_>>())
        };
        if user_id.is_empty() {
            return Err(LauncherError::InboxNotReady);
        }
        let new = send_inbox(&self.shared, &user_id, paths).await?;
        self.dismiss(id);
        Ok(new)
    }

    pub async fn inbox_save(&self, batches: Vec<String>) -> Result<TransferId, LauncherError> {
        inbox_save(&self.shared, batches).await
    }

    pub fn inbox_skip(&self) {
        self.shared.inner.lock().unwrap().inbox_hidden = true;
        self.shared.publish();
    }

    pub async fn send(&self, peer_id: &str, paths: Vec<PathBuf>) -> Result<TransferId, LauncherError> {
        super::client::send(&self.shared, peer_id, paths).await
    }

    pub async fn resume(&self, id: &str) -> Result<(), LauncherError> {
        super::client::resume(&self.shared, id).await
    }

    pub async fn retry_file(&self, id: &str, index: usize) -> Result<TransferId, LauncherError> {
        super::client::retry_file(&self.shared, id, index).await
    }

    pub async fn cancel(&self, id: &str) {
        super::client::cancel(&self.shared, id).await
    }

    pub fn answer(&self, offer: u64, accept: bool) {
        let reply = {
            let mut inner = self.shared.inner.lock().unwrap();
            inner.offers.iter_mut().find(|p| p.view.id == offer).and_then(|p| p.reply.take())
        };
        if let Some(r) = reply {
            let _ = r.send(accept);
        }
    }

    pub fn dismiss(&self, id: &str) {
        let mut inner = self.shared.inner.lock().unwrap();
        if let Some(l) = inner.live(id)
            && (l.t.state.is_final()
                || l.t.state == State::Interrupted && l.t.direction == Direction::Receive)
        {
            l.dismissed = true;
        }
        inner.transfers.retain(|l| !(l.dismissed && l.t.state.is_final()));
        drop(inner);
        self.shared.publish();
    }
}

fn connected_ip(s: &Snapshot) -> Option<IpAddr> {
    s.connected.as_ref().and_then(|c| c.ip.parse().ok())
}

fn share_root(cfg: &TransferConfig, d: &DrivesSnapshot) -> Option<PathBuf> {
    let s = d.drives.iter().find(|s| s.kind == DriveKind::Share)?;
    (s.state == DriveState::Connected)
        .then(|| cfg.share_override.clone().unwrap_or_else(|| PathBuf::from(format!("{}:\\", s.letter))))
}

async fn run(
    shared: Arc<Shared>,
    mut net: watch::Receiver<Snapshot>,
    mut drives: watch::Receiver<DrivesSnapshot>,
) {
    let mut tick = tokio::time::interval(shared.cfg().tick);
    let mut last_presence = Instant::now();
    loop {
        let (ip, me, my_peer) = {
            let snap = net.borrow();
            (connected_ip(&snap), snap.account.clone(), snap.connected.as_ref().map(|c| c.name.clone()))
        };
        let share = if shared.cfg().supported { share_root(shared.cfg(), &drives.borrow()) } else { None };
        let scan = {
            let mut inner = shared.inner.lock().unwrap();
            inner.ip = ip;
            if me.is_some() {
                inner.me = me;
            }
            if let Some(p) = my_peer {
                inner.my_peer = p;
            }
            // First sight of the share, at start or when it comes back: look for mail right away.
            let fresh = share.is_some() && (inner.share.is_none() || inner.inbox_scanned.is_none());
            inner.share = share;
            let due = inner.inbox_scanned.is_none_or(|t| t.elapsed() >= shared.cfg().inbox_every);
            inner.share.is_some()
                && inner.me.as_ref().is_some_and(|m| !m.user_id.is_empty())
                && (fresh || due)
        };
        if scan {
            scan_inbox(&shared).await;
        }
        let _ = shared.reconcile().await;
        let on = shared.inner.lock().unwrap().listening.is_some();
        if on && last_presence.elapsed() >= shared.cfg().presence_every {
            last_presence = Instant::now();
            if let Err(e) = shared.deps.directory.presence(true).await {
                tracing::warn!(target: "polym_core::transfer", code = e.code(), "không báo được trạng thái nhận file");
            }
        }
        shared.sweep();
        tokio::select! {
            changed = net.changed() => if changed.is_err() { return },
            changed = drives.changed() => if changed.is_err() { return },
            _ = tick.tick() => {}
        }
    }
}

fn inbox_view(batches: &[Batch], hidden: bool) -> InboxView {
    let mut by_sender: Vec<InboxSender> = Vec::new();
    for b in batches {
        let name = display(&b.meta.from.name, &b.meta.from.email).to_string();
        let i = match by_sender.iter().position(|s| s.name == name) {
            Some(i) => i,
            None => {
                by_sender.push(InboxSender { name, ..Default::default() });
                by_sender.len() - 1
            }
        };
        let s = &mut by_sender[i];
        s.files += b.meta.files.len();
        s.bytes += b.meta.files.iter().map(|f| f.size).sum::<u64>();
        s.batches.push(b.id.clone());
    }
    InboxView { by_sender, hidden }
}

// Runs a blocking file operation on the share with the configured time limit.
async fn on_share<T: Send + 'static>(shared: &Shared, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    tokio::time::timeout(shared.cfg().fs_timeout, tokio::task::spawn_blocking(f)).await.ok()?.ok()
}

pub(crate) async fn scan_inbox(shared: &Arc<Shared>) {
    let (share, user_id) = {
        let mut inner = shared.inner.lock().unwrap();
        inner.inbox_scanned = Some(Instant::now());
        match (inner.share.clone(), inner.me.as_ref().map(|m| m.user_id.clone())) {
            (Some(s), Some(u)) if !u.is_empty() => (s, u),
            _ => return,
        }
    };
    let Some(Ok(batches)) = on_share(shared, move || inbox::list(&share, &user_id)).await else {
        tracing::warn!(target: "polym_core::transfer", "không đọc được hộp thư");
        return;
    };
    let count: usize = batches.iter().map(|b| b.meta.files.len()).sum();
    let notify = {
        let mut inner = shared.inner.lock().unwrap();
        inner.batches = batches;
        let more = count > inner.inbox_notified;
        inner.inbox_notified = count;
        more.then(|| inbox_view(&inner.batches, inner.inbox_hidden))
    };
    if let Some(v) = notify {
        shared.deps.notify.inbox(&v);
    }
    shared.publish();
}

fn sent_at() -> String {
    time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

async fn send_inbox(
    shared: &Arc<Shared>,
    user_id: &str,
    paths: Vec<PathBuf>,
) -> Result<TransferId, LauncherError> {
    let (share, me, my_peer) = {
        let inner = shared.inner.lock().unwrap();
        (inner.share.clone(), inner.me.clone(), inner.my_peer.clone())
    };
    let (Some(share), Some(me)) = (share, me.filter(|m| !m.user_id.is_empty())) else {
        return Err(LauncherError::InboxNotReady);
    };
    if paths.is_empty() {
        return Err(LauncherError::P2pFileRead);
    }
    let to =
        shared.deps.directory.users().await.ok().and_then(|us| us.into_iter().find(|u| u.user_id == user_id));
    let to_name = to.as_ref().map(|u| display(&u.name, &u.email).to_string()).unwrap_or_default();
    let files = paths
        .iter()
        .map(|p| {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let mut f = FileEntry::new(&name, std::fs::metadata(p).map(|m| m.len()).unwrap_or(0), "");
            f.path = Some(p.clone());
            f
        })
        .collect();
    let mut t = Transfer {
        id: uuid::Uuid::new_v4().to_string(),
        direction: Direction::Send,
        via: Via::Inbox,
        peer: PeerRef { user_id: user_id.into(), user_name: to_name, ..Default::default() },
        files,
        root: None,
        state: State::Copying,
        error: None,
        updated_at: 0,
        remote_id: None,
    };
    t.touch();
    let id = t.id.clone();
    shared.add(t);
    let from = MetaFrom {
        user_id: me.user_id.clone(),
        name: me.name.clone(),
        email: me.email.clone(),
        peer_name: my_peer,
    };
    let batch = inbox::batch_id(time::OffsetDateTime::now_utc());
    let (sh, tid, to) = (Arc::clone(shared), id.clone(), user_id.to_string());
    tokio::spawn(async move {
        let progress_shared = Arc::clone(&sh);
        let progress_id = tid.clone();
        let result = tokio::task::spawn_blocking(move || {
            let mut done = 0u64;
            inbox::send(&share, &to, &batch, from, sent_at(), &paths, &mut |n| {
                done += n;
                let mut inner = progress_shared.inner.lock().unwrap();
                if let Some(l) = inner.live(&progress_id) {
                    // Spread the running total over the files in order, for the per-file bars.
                    let mut left = done;
                    for f in l.t.files.iter_mut() {
                        f.done_bytes = left.min(f.size);
                        left -= f.done_bytes;
                    }
                    l.meter.record(done);
                }
                drop(inner);
                progress_shared.progress();
            })
        })
        .await
        .unwrap_or(Err(LauncherError::InboxWrite));
        let t = sh.update(&tid, |l| match &result {
            Ok(sent) => {
                for (f, s) in l.t.files.iter_mut().zip(sent) {
                    match s {
                        Sent::Copied(w) => {
                            f.state = FileState::Done;
                            f.done_bytes = f.size;
                            f.sha256.clone_from(&w.sha256);
                        }
                        Sent::Failed(e) => {
                            f.state = FileState::Failed;
                            f.error = Some(*e);
                        }
                    }
                }
                let ok = l.t.files.iter().any(|f| f.state == FileState::Done);
                l.t.state = if ok { State::Done } else { State::Failed };
                l.t.error = (!ok).then(|| l.t.files.iter().find_map(|f| f.error)).flatten();
            }
            Err(e) => {
                l.t.state = State::Failed;
                l.t.error = Some(*e);
            }
        });
        if let Some(t) = t {
            tracing::info!(target: "polym_core::transfer", files = t.files.len(), bytes = t.total(), result = if t.state == State::Done { "inbox" } else { "failed" }, "gửi vào hộp thư");
        }
    });
    Ok(id)
}

async fn inbox_save(shared: &Arc<Shared>, ids: Vec<String>) -> Result<TransferId, LauncherError> {
    let batches: Vec<Batch> = {
        let inner = shared.inner.lock().unwrap();
        inner.batches.iter().filter(|b| ids.contains(&b.id)).cloned().collect()
    };
    let Some(first) = batches.first() else { return Err(LauncherError::FileGone) };
    let sender = display(&first.meta.from.name, &first.meta.from.email).to_string();
    let root = shared.deps.settings.receive_root();
    let files: Vec<FileEntry> = batches
        .iter()
        .flat_map(|b| b.meta.files.iter().map(|f| FileEntry::new(&f.name, f.size, &f.sha256)))
        .collect();
    let mut t = Transfer {
        id: uuid::Uuid::new_v4().to_string(),
        direction: Direction::Receive,
        via: Via::Inbox,
        peer: PeerRef {
            user_id: first.meta.from.user_id.clone(),
            user_name: sender.clone(),
            peer_name: first.meta.from.peer_name.clone(),
            ..Default::default()
        },
        files,
        root: Some(root.clone()),
        state: State::Copying,
        error: None,
        updated_at: 0,
        remote_id: None,
    };
    t.touch();
    let id = t.id.clone();
    shared.add(t);
    let (sh, tid) = (Arc::clone(shared), id.clone());
    tokio::spawn(async move {
        let dest = root.join(safe_name(&sender));
        let mut index = 0usize;
        for b in batches {
            for i in 0..b.meta.files.len() {
                let (bb, d, ps, pid, k) = (b.clone(), dest.clone(), Arc::clone(&sh), tid.clone(), index);
                let r = tokio::task::spawn_blocking(move || {
                    let mut done = 0u64;
                    inbox::save(&bb, i, &d, &mut |n| {
                        done += n;
                        if let Some(l) = ps.inner.lock().unwrap().live(&pid) {
                            l.t.files[k].done_bytes = done;
                            let total = l.t.done();
                            l.meter.record(total);
                        }
                        ps.progress();
                    })
                })
                .await
                .unwrap_or(Err(LauncherError::InboxWrite));
                sh.update(&tid, |l| {
                    let f = &mut l.t.files[k];
                    match r {
                        Ok(Saved::To(p)) => {
                            f.state = FileState::Done;
                            f.done_bytes = f.size;
                            f.saved_as = Some(p);
                        }
                        // Another machine of this user saved it first: nothing to report.
                        Ok(Saved::Gone) => f.state = FileState::Done,
                        Err(e) => {
                            f.state = FileState::Failed;
                            f.error = Some(e);
                        }
                    }
                });
                index += 1;
            }
            let bb = b.clone();
            let _ = tokio::task::spawn_blocking(move || inbox::finish(&bb)).await;
        }
        let t = sh.update(&tid, |l| {
            let ok = l.t.files.iter().any(|f| f.state == FileState::Done);
            l.t.state = if ok { State::Done } else { State::Failed };
            l.t.error = (!ok).then(|| l.t.files.iter().find_map(|f| f.error)).flatten();
        });
        if let Some(t) = t {
            let saved = t.files.iter().filter(|f| f.saved_as.is_some()).count();
            tracing::info!(target: "polym_core::transfer", files = t.files.len(), saved, bytes = t.total(), result = "inbox_saved", "nhận từ hộp thư");
        }
        scan_inbox(&sh).await;
    });
    Ok(id)
}
