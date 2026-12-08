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
    let _ = OLD_IP;
}
