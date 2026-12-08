mod support;

use polym_core::drives::cleanup::cleanup;
use polym_core::drives::{DriveKind, LetterState};
use support::{FakeConfig, FakeDriveOs, SERVER_IP};

// FR-018: uninstall removes what the launcher added and nothing else.
#[test]
fn removes_only_what_the_launcher_owns() {
    let os = FakeDriveOs::new();
    os.mapped('P', &DriveKind::Share.unc(SERVER_IP));
    os.mapped('R', r"\\nas\photos");
    os.set('T', LetterState::Network { remote: DriveKind::Tool.unc(SERVER_IP), available: false });
    os.mapped('Z', &DriveKind::Share.unc(SERVER_IP));
    os.creds.lock().unwrap().insert(SERVER_IP, "x".into());
    *os.zone.lock().unwrap() = Some(SERVER_IP);
    let config = FakeConfig::with_ip(SERVER_IP);

    cleanup(os.as_ref(), config.as_ref());

    assert_eq!(os.state('P'), LetterState::Free);
    assert_eq!(os.state('T'), LetterState::Free);
    assert!(matches!(os.state('R'), LetterState::Network { .. }), "ổ của người dùng còn nguyên");
    assert!(matches!(os.state('Z'), LetterState::Network { .. }), "ổ gắn tay ở ký tự khác còn nguyên");
    assert!(os.creds.lock().unwrap().is_empty());
    assert_eq!(*os.zone.lock().unwrap(), None);
    for kind in DriveKind::ALL {
        assert!(os.calls().contains(&format!("clear_label {SERVER_IP} {}", kind.share())));
    }
}

#[test]
fn errors_do_not_stop_the_rest() {
    let os = FakeDriveOs::new();
    os.mapped('P', &DriveKind::Share.unc(SERVER_IP));
    os.mapped('T', &DriveKind::Tool.unc(SERVER_IP));
    os.fail_unmap('P', &[2401]);
    let config = FakeConfig::with_ip(SERVER_IP);

    cleanup(os.as_ref(), config.as_ref());

    assert_eq!(os.state('T'), LetterState::Free);
    assert_eq!(os.count("delete_credential"), 1);
    assert_eq!(os.count("clear_zone"), 1);
}

#[test]
fn nothing_to_do_before_the_first_mapping() {
    let os = FakeDriveOs::new();
    os.mapped('P', r"\\nas\photos");
    cleanup(os.as_ref(), FakeConfig::new().as_ref());
    assert!(os.calls().is_empty());
}
