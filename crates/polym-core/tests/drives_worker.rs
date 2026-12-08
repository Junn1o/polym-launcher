mod support;

use std::sync::Arc;
use std::time::Duration;

use polym_core::drives::worker::{DrivesDeps, DrivesHandle, RETRY_DELAYS};
use polym_core::drives::{DriveConfig, DriveKind, DriveState, DrivesSnapshot};
use polym_core::error::LauncherError;
use polym_core::flow::state::{AppState, ConnectedInfo, Snapshot};
use support::{FakeConfig, FakeDriveOs, FakePrivate, OLD_IP, SERVER_IP, SMB_PASSWORD};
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

// US2 (a): a rotated password is fetched again and retried exactly once (FR-003).
#[tokio::test]
async fn wrong_password_fetches_the_credential_once_more() {
    let private = FakePrivate::new();
    private.smb(vec![Ok((SERVER_IP, "cũ")), Ok((SERVER_IP, "mới"))]);
    let os = FakeDriveOs::new();
    os.fail_map('P', &[1326]);
    let w = world_with(os, FakeConfig::new(), private, connected());
    settle(&w, |s| all(s, DriveState::Connected)).await;
    assert_eq!(w.private.smb_calls(), 2);
    assert_eq!(w.os.creds.lock().unwrap().get(&SERVER_IP).map(String::as_str), Some("mới"));
    assert_eq!(w.os.count("map P"), 2);
    assert_eq!(w.os.passwords.lock().unwrap().last().unwrap().as_deref(), Some("mới"));

    let os = FakeDriveOs::new();
    os.fail_map('P', &[1326, 1326]);
    let w = world_with(os, FakeConfig::new(), FakePrivate::new(), connected());
    let snap = settle(&w, |s| s.get(DriveKind::Share).state == DriveState::Error).await;
    assert_eq!(snap.get(DriveKind::Share).error.unwrap().code, LauncherError::SmbAuth);
    assert_eq!(w.private.smb_calls(), 2, "chỉ lấy lại đúng một lần");
    assert_eq!(w.os.count("map P"), 2);
    assert_eq!(snap.get(DriveKind::Release).state, DriveState::Connected);
}

// US2 (b): the gateway is down but a credential was saved before.
#[tokio::test]
async fn failed_fetch_still_maps_with_the_saved_credential() {
    let private = FakePrivate::new();
    private.smb(vec![Err(LauncherError::NoNetwork)]);
    let w = world_with(FakeDriveOs::new(), FakeConfig::with_ip(SERVER_IP), private, connected());
    settle(&w, |s| all(s, DriveState::Connected)).await;
    assert_eq!(w.os.count("save_credential"), 0);
    assert!(w.os.passwords.lock().unwrap().iter().all(Option::is_none));
    assert_eq!(w.os.count("map "), 3);
}

// US2 (c): the server does not answer yet (FR-017).
#[tokio::test]
async fn unreachable_server_is_retried_for_thirty_seconds_at_most() {
    assert_eq!(RETRY_DELAYS.map(|d| d.as_secs()), [2, 4, 8, 16]);
    assert!(RETRY_DELAYS.iter().sum::<Duration>() <= Duration::from_secs(30));

    let os = FakeDriveOs::new();
    os.fail_map('P', &[53; 9]);
    os.fail_map('R', &[53; 9]);
    let w = world_with(os, FakeConfig::new(), FakePrivate::new(), connected());
    let snap = settle(&w, |s| {
        s.get(DriveKind::Tool).state != DriveState::Connecting
            && s.get(DriveKind::Release).state == DriveState::Error
    })
    .await;
    let share = snap.get(DriveKind::Share).error.unwrap();
    assert_eq!(share.code, LauncherError::SmbUnreachable);
    assert_eq!(share.win32, Some(53));
    assert_eq!(w.os.count("map P"), 1 + RETRY_DELAYS.len());
    assert_eq!(w.os.count("map R"), 1, "đã hết lượt chờ thì ổ sau không chờ lại");
    assert_eq!(snap.get(DriveKind::Tool).state, DriveState::Connected);
}

// US2 (d): FR-015.
#[tokio::test]
async fn losing_the_network_puts_every_drive_on_hold() {
    let w = world(connected());
    settle(&w, |s| all(s, DriveState::Connected)).await;
    let calls = w.os.calls().len();
    w.net.send(offline()).unwrap();
    settle(&w, |s| all(s, DriveState::Waiting)).await;
    assert_eq!(w.os.calls().len(), calls, "không gọi Windows khi mất mạng");
    w.net.send(connected()).unwrap();
    settle(&w, |s| all(s, DriveState::Connected) && w.private.smb_calls() == 2).await;
}

// US2 (e): nothing to do when every drive is right.
#[tokio::test]
async fn healthy_drives_are_left_alone() {
    let os = FakeDriveOs::new();
    for kind in DriveKind::ALL {
        os.mapped(kind.default_letter(), &kind.unc(SERVER_IP));
    }
    let w = world_with(os, FakeConfig::with_ip(SERVER_IP), FakePrivate::new(), connected());
    settle(&w, |s| all(s, DriveState::Connected)).await;
    assert_eq!(w.os.count("map "), 0);
    assert_eq!(w.os.count("unmap"), 0);
}

// US2 (f): the server moved to another IP.
#[tokio::test]
async fn a_new_server_ip_moves_drives_credential_zone_and_labels() {
    let os = FakeDriveOs::new();
    for kind in DriveKind::ALL {
        os.mapped(kind.default_letter(), &kind.unc(OLD_IP));
    }
    let w = world_with(os, FakeConfig::with_ip(OLD_IP), FakePrivate::new(), connected());
    settle(&w, |s| all(s, DriveState::Connected)).await;
    for kind in DriveKind::ALL {
        let l = kind.default_letter();
        assert_eq!(w.os.count(&format!("unmap {l}")), 1);
        assert!(w.os.calls().contains(&format!("map {l} {} polym", kind.unc(SERVER_IP))));
        assert!(w.os.calls().contains(&format!("clear_label {OLD_IP} {}", kind.share())));
    }
    assert!(w.os.calls().contains(&format!("delete_credential {OLD_IP}")));
    assert_eq!(*w.os.zone.lock().unwrap(), Some(SERVER_IP));
    assert_eq!(w.config.server_ip(), Some(SERVER_IP));
}

// FR-023: open files are never forced closed.
#[tokio::test]
async fn open_files_keep_the_old_drive() {
    let os = FakeDriveOs::new();
    os.set(
        'T',
        polym_core::drives::LetterState::Network { remote: DriveKind::Tool.unc(SERVER_IP), available: false },
    );
    os.fail_unmap('T', &[2401]);
    let w = world_with(os, FakeConfig::with_ip(SERVER_IP), FakePrivate::new(), connected());
    let snap = settle(&w, |s| s.get(DriveKind::Tool).state == DriveState::Error).await;
    assert_eq!(snap.get(DriveKind::Tool).error.unwrap().code, LauncherError::DriveInUse);
    assert_eq!(w.os.count("map T"), 0);
}
