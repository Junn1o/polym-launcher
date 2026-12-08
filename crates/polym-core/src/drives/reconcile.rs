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

// A remote path the launcher mapped itself: one of the three shares on the current or previous server IP.
pub fn is_ours(remote: &str, ips: &[Ipv4Addr]) -> bool {
    ips.iter().any(|ip| DriveKind::ALL.iter().any(|k| same_path(remote, &k.unc(*ip))))
}

// What to do with the letter configured for `kind`, given what Windows reports for it.
// Anything the launcher did not map is never touched (FR-016).
pub fn decide(kind: DriveKind, ip: Ipv4Addr, old_ip: Option<Ipv4Addr>, state: &LetterState) -> Action {
    match state {
        LetterState::Free => Action::Map,
        LetterState::Local => Action::Taken,
        LetterState::Network { remote, available } => {
            if *available && same_path(remote, &kind.unc(ip)) {
                Action::Keep
            } else if is_ours(remote, &[Some(ip), old_ip].into_iter().flatten().collect::<Vec<_>>()) {
                Action::Remap
            } else {
                Action::Taken
            }
        }
    }
}
