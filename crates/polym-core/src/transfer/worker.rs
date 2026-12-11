use std::collections::VecDeque;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::net::TcpListener;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

use super::net::{Cidr, NETBIRD_RANGE};
use super::store::Store;
use super::{
    Direction, Directory, FileState, FileView, Notify, OfferView, PeerEntry, ReceiveOs, ReceiveSettings, State,
    Transfer, TransferId, TransferView, TransfersView, now_secs,
};
use crate::error::LauncherError;
use crate::features::SharedFeatures;
use crate::flow::state::Snapshot;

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
    pub last_data: Instant,
    pub dismissed: bool,
}

impl Live {
    pub fn new(t: Transfer) -> Self {
        Self { t, meter: Meter::default(), cancel: Arc::new(AtomicBool::new(false)), last_data: Instant::now(), dismissed: false }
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
}

impl Inner {
    pub fn live(&mut self, id: &str) -> Option<&mut Live> {
        self.transfers.iter_mut().find(|l| l.t.id == id)
    }
}

pub(crate) struct Shared {
    pub deps: TransferDeps,
    pub store: Store,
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
        let due = self.inner.lock().unwrap().last_progress.is_none_or(|t| t.elapsed() >= Duration::from_millis(250));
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
            inbox: Default::default(),
        }
    }

    // Saves an unfinished transfer, or forgets the record of one that ended.
    pub fn persist(&self, t: &Transfer) {
        let res = if t.state.is_final() {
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
        inner.transfers.retain(|l| l.t.id != t.id);
        inner.transfers.insert(0, Live::new(t));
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
        let on = self.cfg().supported && self.deps.features.get().send_file && self.deps.settings.receive_files();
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
        if let Some(old) = self.inner.lock().unwrap().listening.take() {
            old.task.abort();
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
    let folder = t
        .files
        .iter()
        .find_map(|f| f.saved_as.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf())));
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
    pub fn spawn(deps: TransferDeps, net: watch::Receiver<Snapshot>) -> Self {
        let store = Store::new(deps.state_dir.clone());
        let mut inner = Inner { ip: connected_ip(&net.borrow()), ..Inner::default() };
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
        inner.transfers.sort_by(|a, b| b.t.updated_at.cmp(&a.t.updated_at));
        let (view, _) = watch::channel(TransfersView::default());
        let shared = Arc::new(Shared { deps, store, inner: Mutex::new(inner), view, reconcile_lock: Default::default() });
        shared.sweep();
        shared.publish();
        tokio::spawn(run(Arc::clone(&shared), net));
        Self { shared }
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
        Ok(super::DirectoryView { peers, others: Vec::new(), share_ready: false })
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
            && (l.t.state.is_final() || l.t.state == State::Interrupted && l.t.direction == Direction::Receive)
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

async fn run(shared: Arc<Shared>, mut net: watch::Receiver<Snapshot>) {
    let mut tick = tokio::time::interval(shared.cfg().tick);
    let mut last_presence = Instant::now();
    loop {
        let ip = connected_ip(&net.borrow());
        shared.inner.lock().unwrap().ip = ip;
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
            _ = tick.tick() => {}
        }
    }
}
