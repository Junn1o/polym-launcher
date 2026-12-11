use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use polym_core::drives::{DriveKind, DriveState, DriveStatus, DrivesSnapshot};
use polym_core::error::LauncherError;
use polym_core::features::SharedFeatures;
use polym_core::flow::state::{AppState, ConnectedInfo, Snapshot};
use polym_core::onboard::Idp;
use polym_core::recovery::AccountInfo;
use polym_core::transfer::net::Cidr;
use polym_core::transfer::worker::{TransferConfig, TransferDeps, TransferHandle};
use polym_core::transfer::{
    Directory, InboxView, Notify, OfferView, PeerEntry, ReceiveOs, ReceiveSettings, TransfersView, UserEntry,
};
use tokio::sync::watch;

#[derive(Default)]
pub struct FakeDirectory {
    pub peers: Mutex<Vec<PeerEntry>>,
    pub users: Mutex<Vec<UserEntry>>,
    pub peer_calls: AtomicUsize,
    pub presence: Mutex<Vec<bool>>,
}

#[async_trait]
impl Directory for FakeDirectory {
    async fn peers(&self) -> Result<Vec<PeerEntry>, LauncherError> {
        self.peer_calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.peers.lock().unwrap().clone())
    }

    async fn users(&self) -> Result<Vec<UserEntry>, LauncherError> {
        Ok(self.users.lock().unwrap().clone())
    }

    async fn presence(&self, receiving: bool) -> Result<(), LauncherError> {
        self.presence.lock().unwrap().push(receiving);
        Ok(())
    }
}

pub struct FakeReceiveOs {
    pub free: AtomicU64,
    pub hidden: Mutex<Vec<PathBuf>>,
}

impl Default for FakeReceiveOs {
    fn default() -> Self {
        Self { free: AtomicU64::new(u64::MAX / 2), hidden: Mutex::default() }
    }
}

impl ReceiveOs for FakeReceiveOs {
    fn free_space(&self, _: &Path) -> io::Result<u64> {
        Ok(self.free.load(Ordering::SeqCst))
    }

    fn hide(&self, dir: &Path) -> io::Result<()> {
        self.hidden.lock().unwrap().push(dir.to_path_buf());
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeNotify {
    pub offers: Mutex<Vec<OfferView>>,
    pub pending: Mutex<Vec<usize>>,
    pub received: Mutex<Vec<(String, usize, PathBuf)>>,
    pub inbox: Mutex<Vec<InboxView>>,
    pub receiving: Mutex<Vec<bool>>,
}

impl Notify for FakeNotify {
    fn offer_arrived(&self, offer: &OfferView) {
        self.offers.lock().unwrap().push(offer.clone());
    }

    fn offers_pending(&self, count: usize) {
        self.pending.lock().unwrap().push(count);
    }

    fn received(&self, sender: &str, files: usize, dir: &Path) {
        self.received.lock().unwrap().push((sender.to_string(), files, dir.to_path_buf()));
    }

    fn inbox(&self, inbox: &InboxView) {
        self.inbox.lock().unwrap().push(inbox.clone());
    }

    fn receiving(&self, on: bool) {
        self.receiving.lock().unwrap().push(on);
    }
}

pub struct MemSettings {
    pub receive: AtomicBool,
    pub root: Mutex<PathBuf>,
    pub custom: Mutex<Option<PathBuf>>,
    pub dismissed: AtomicBool,
}

impl ReceiveSettings for MemSettings {
    fn receive_files(&self) -> bool {
        self.receive.load(Ordering::SeqCst)
    }

    fn set_receive_files(&self, on: bool) {
        self.receive.store(on, Ordering::SeqCst);
    }

    fn receive_root(&self) -> PathBuf {
        self.custom.lock().unwrap().clone().unwrap_or_else(|| self.root.lock().unwrap().clone())
    }

    fn set_receive_dir(&self, dir: Option<PathBuf>) {
        *self.custom.lock().unwrap() = dir;
    }

    fn invite_dismissed(&self) -> bool {
        self.dismissed.load(Ordering::SeqCst)
    }

    fn dismiss_invite(&self) {
        self.dismissed.store(true, Ordering::SeqCst);
    }
}

pub fn connected(ip: &str) -> Snapshot {
    connected_as(ip, "u-me", "Tôi")
}

pub fn connected_as(ip: &str, user_id: &str, name: &str) -> Snapshot {
    let info = ConnectedInfo { ip: ip.into(), name: "may".into(), peers_online: 1 };
    let me = AccountInfo::new(&format!("{user_id}@cty.vn"), name, Idp::Local, "user").with_user_id(user_id);
    Snapshot::new(&AppState::Connected(info), false, Some(&me))
}

pub fn share(state: DriveState) -> DrivesSnapshot {
    let s = |kind, letter, state| DriveStatus { kind, letter, state, error: None };
    DrivesSnapshot {
        drives: vec![
            s(DriveKind::Share, 'P', state),
            s(DriveKind::Release, 'R', DriveState::Connected),
            s(DriveKind::Tool, 'T', DriveState::Connected),
        ],
        server: None,
        busy: false,
    }
}

pub fn offline() -> Snapshot {
    Snapshot::new(&AppState::Connecting, false, None)
}

pub fn peer(id: &str, name: &str, ip: &str) -> PeerEntry {
    PeerEntry {
        peer_id: id.into(),
        peer_name: format!("may-{id}"),
        user_id: format!("u-{id}"),
        user_name: name.into(),
        email: format!("{id}@cty.vn"),
        ip: ip.into(),
        receiving: true,
    }
}

pub fn test_config() -> TransferConfig {
    TransferConfig {
        port: 0,
        range: Cidr::parse("127.0.0.0/8").unwrap(),
        offer_timeout: Duration::from_secs(5),
        reconnect_window: Duration::from_secs(10),
        idle_window: Duration::from_secs(10),
        presence_every: Duration::from_secs(3600),
        tick: Duration::from_millis(100),
        ..TransferConfig::default()
    }
}

pub struct Node {
    pub handle: TransferHandle,
    pub view: watch::Receiver<TransfersView>,
    pub directory: Arc<FakeDirectory>,
    pub os: Arc<FakeReceiveOs>,
    pub notify: Arc<FakeNotify>,
    pub settings: Arc<MemSettings>,
    pub features: Arc<SharedFeatures>,
    pub net: watch::Sender<Snapshot>,
    pub drives: watch::Sender<DrivesSnapshot>,
    pub share: PathBuf,
    pub root: PathBuf,
    pub state_dir: PathBuf,
    pub tmp: Arc<tempfile::TempDir>,
}

pub struct NodeOpts {
    pub config: TransferConfig,
    pub receive: bool,
    pub ip: Option<&'static str>,
    // Reuse the folders of an earlier node, as after a launcher restart.
    pub tmp: Option<Arc<tempfile::TempDir>>,
    pub share_ready: bool,
    // The shared drive several nodes see; a fresh folder when absent.
    pub share: Option<PathBuf>,
    pub me: (&'static str, &'static str),
}

impl Default for NodeOpts {
    fn default() -> Self {
        Self {
            config: test_config(),
            receive: true,
            ip: Some("127.0.0.1"),
            tmp: None,
            share_ready: true,
            share: None,
            me: ("u-me", "Tôi"),
        }
    }
}

pub fn node(o: NodeOpts) -> Node {
    let tmp = o.tmp.unwrap_or_else(|| Arc::new(tempfile::tempdir().unwrap()));
    let root = tmp.path().join("Downloads").join("Polym");
    let state_dir = tmp.path().join("transfers");
    let directory = Arc::new(FakeDirectory::default());
    let os = Arc::new(FakeReceiveOs::default());
    let notify = Arc::new(FakeNotify::default());
    let settings = Arc::new(MemSettings {
        receive: AtomicBool::new(o.receive),
        root: Mutex::new(root.clone()),
        custom: Mutex::default(),
        dismissed: AtomicBool::new(false),
    });
    let features = Arc::new(SharedFeatures::default());
    let (net, rx) = watch::channel(o.ip.map(|ip| connected_as(ip, o.me.0, o.me.1)).unwrap_or_else(offline));
    let share_dir = o.share.unwrap_or_else(|| tmp.path().join("P"));
    let (drives, drives_rx) =
        watch::channel(share(if o.share_ready { DriveState::Connected } else { DriveState::Waiting }));
    let mut config = o.config;
    config.share_override = Some(share_dir.clone());
    let deps = TransferDeps {
        os: os.clone(),
        directory: directory.clone(),
        settings: settings.clone(),
        notify: notify.clone(),
        features: features.clone(),
        state_dir: state_dir.clone(),
        config,
    };
    let handle = TransferHandle::spawn(deps, rx, drives_rx);
    let view = handle.subscribe();
    Node {
        handle,
        view,
        directory,
        os,
        notify,
        settings,
        features,
        net,
        drives,
        share: share_dir,
        root,
        state_dir,
        tmp,
    }
}

pub async fn until(
    view: &mut watch::Receiver<TransfersView>,
    what: &str,
    f: impl Fn(&TransfersView) -> bool,
) -> TransfersView {
    let r = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            {
                let v = view.borrow_and_update();
                if f(&v) {
                    return v.clone();
                }
            }
            if view.changed().await.is_err() {
                panic!("view closed");
            }
        }
    })
    .await;
    match r {
        Ok(v) => v,
        Err(_) => panic!("timed out waiting for {what}: {:#?}", view.borrow()),
    }
}

pub async fn eventually(what: &str, f: impl Fn() -> bool) {
    for _ in 0..200 {
        if f() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("timed out waiting for {what}");
}

pub fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}
