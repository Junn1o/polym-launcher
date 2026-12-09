mod support;

use polym_core::drives::reconcile::{Action, decide};
use polym_core::drives::{DriveKind, LetterState};
use support::{OLD_IP, SERVER_IP};

fn net(remote: &str, available: bool) -> LetterState {
    LetterState::Network { remote: remote.into(), available }
}

// US1: first mapping.
#[test]
fn free_letter_is_mapped_and_a_healthy_one_is_kept() {
    for kind in DriveKind::ALL {
        assert_eq!(decide(kind, SERVER_IP, None, &LetterState::Free), Action::Map, "{kind:?}");
        let healthy = net(&kind.unc(SERVER_IP), true);
        assert_eq!(decide(kind, SERVER_IP, None, &healthy), Action::Keep, "{kind:?}");
    }
    let upper = net(r"\\100.89.253.110\POLYM-TOOL\", true);
    assert_eq!(
        decide(DriveKind::Tool, SERVER_IP, None, &upper),
        Action::Keep,
        "so sánh không phân biệt hoa thường"
    );
}

// US2: repair only what the launcher owns.
#[test]
fn launcher_drives_that_are_wrong_or_down_are_remapped() {
    let down = net(&DriveKind::Share.unc(SERVER_IP), false);
    assert_eq!(decide(DriveKind::Share, SERVER_IP, None, &down), Action::Remap);
    let other_share = net(&DriveKind::Tool.unc(SERVER_IP), true);
    assert_eq!(decide(DriveKind::Share, SERVER_IP, None, &other_share), Action::Remap);
    let old_server = net(&DriveKind::Share.unc(OLD_IP), true);
    assert_eq!(decide(DriveKind::Share, SERVER_IP, Some(OLD_IP), &old_server), Action::Remap, "IP đổi");
}

#[test]
fn drives_the_launcher_does_not_own_are_never_touched() {
    for state in [
        LetterState::Local,
        net(r"\\nas\photos", true),
        net(r"\\nas\photos", false),
        net(r"\\100.89.253.110\other", true),
        net(&DriveKind::Share.unc(OLD_IP), true),
    ] {
        assert_eq!(decide(DriveKind::Share, SERVER_IP, None, &state), Action::Taken, "{state:?}");
    }
}
