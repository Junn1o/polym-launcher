mod support;

use std::sync::Arc;
use std::time::Duration;

use polym_core::drives::worker::{DrivesDeps, DrivesHandle};
use polym_core::drives::{DriveConfig, DriveKind, DriveState, DrivesSnapshot};
use polym_core::error::LauncherError;
use polym_core::flow::state::{AppState, ConnectedInfo, Snapshot};
use support::{FakeConfig, FakeDriveOs, FakePrivate, SERVER_IP, SMB_PASSWORD};
use tokio::sync::watch;

pub fn connected() -> Snapshot {
    let info = ConnectedInfo { ip: "100.89.10.5".into(), name: "may-an".into(), peers_online: 2 };
    Snapshot::new(&AppState::Connected(info), false, None)
}

pub fn offline() -> Snapshot {
    Snapshot::new(&AppState::Connecting, false, None)
}

struct World {
    os: Arc<FakeDriveOs>,
    config: Arc<FakeConfig>,
    private: Arc<FakePrivate>,
    net: watch::Sender<Snapshot>,
    drives: DrivesHandle,
}

fn world_with(
    os: Arc<FakeDriveOs>,
    config: Arc<FakeConfig>,
    private: Arc<FakePrivate>,
    start: Snapshot,
) -> World {
    let (net, rx) = watch::channel(start);
    let deps = DrivesDeps {
        os: os.clone(),
        config: config.clone(),
        private: private.clone(),
        retry_delays: vec![Duration::from_millis(5); 4],
    };
    let drives = DrivesHandle::start(deps, rx);
    World { os, config, private, net, drives }
}

fn world(start: Snapshot) -> World {
    world_with(FakeDriveOs::new(), FakeConfig::new(), FakePrivate::new(), start)
}

async fn settle(w: &World, pred: impl Fn(&DrivesSnapshot) -> bool) -> DrivesSnapshot {
    let mut rx = w.drives.subscribe();
    let r = tokio::time::timeout(Duration::from_secs(3), rx.wait_for(|s| !s.busy && pred(s))).await;
    let snap = w.drives.snapshot();
    assert!(r.is_ok(), "không đạt trạng thái mong đợi: {snap:?}\ncalls: {:?}", w.os.calls());
    snap
}

fn all(s: &DrivesSnapshot, state: DriveState) -> bool {
    s.drives.iter().all(|d| d.state == state)
}

#[tokio::test]
async fn waits_while_offline_then_maps_everything_on_connect() {
    let w = world(offline());
    let snap = w.drives.snapshot();
    assert!(all(&snap, DriveState::Waiting), "{snap:?}");
    assert_eq!(w.private.smb_calls(), 0);
    assert!(w.os.calls().is_empty());

    w.net.send(connected()).unwrap();
    let snap = settle(&w, |s| all(s, DriveState::Connected)).await;
    assert_eq!(w.private.smb_calls(), 1);
    assert_eq!(w.os.creds.lock().unwrap().get(&SERVER_IP).map(String::as_str), Some(SMB_PASSWORD));
    assert_eq!(*w.os.zone.lock().unwrap(), Some(SERVER_IP));
    for kind in DriveKind::ALL {
        let want = format!("map {} {} polym", kind.default_letter(), kind.unc(SERVER_IP));
        assert!(w.os.calls().contains(&want), "{want}: {:?}", w.os.calls());
        assert_eq!(
            w.os.labels.lock().unwrap().get(&format!("{SERVER_IP}#{}", kind.share())).map(String::as_str),
            Some(kind.label())
        );
    }
    assert!(w.os.passwords.lock().unwrap().iter().all(|p| p.as_deref() == Some(SMB_PASSWORD)));
    assert_eq!(w.config.server_ip(), Some(SERVER_IP));
    let server = snap.server.clone().unwrap();
    assert_eq!(server.ip, "100.89.253.110");
    assert_eq!(server.host, "polym-server.netbird.selfhosted");
    assert_eq!(snap.get(DriveKind::Share).letter, 'P');
}

#[tokio::test]
async fn elevated_launcher_maps_nothing() {
    let os = FakeDriveOs::new();
    os.elevated.store(true, std::sync::atomic::Ordering::SeqCst);
    let w = world_with(os, FakeConfig::new(), FakePrivate::new(), connected());
    let snap = settle(&w, |s| all(s, DriveState::Error)).await;
    for d in &snap.drives {
        assert_eq!(d.error.unwrap().code, LauncherError::DriveElevated);
    }
    assert_eq!(w.os.count("map "), 0);
}
