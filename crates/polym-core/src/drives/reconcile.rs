use std::net::Ipv4Addr;

use crate::drives::{DriveKind, LetterState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Keep,
    Map,
    Remap,
    Taken,
}

fn same_path(a: &str, b: &str) -> bool {
    a.trim_end_matches('\\').eq_ignore_ascii_case(b.trim_end_matches('\\'))
}

// What to do with the letter configured for `kind`, given what Windows reports for it.
pub fn decide(kind: DriveKind, ip: Ipv4Addr, _old_ip: Option<Ipv4Addr>, state: &LetterState) -> Action {
    match state {
        LetterState::Free => Action::Map,
        LetterState::Network { remote, available: true } if same_path(remote, &kind.unc(ip)) => Action::Keep,
        _ => Action::Taken,
    }
}
