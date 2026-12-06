use super::status::{DaemonStatus, NetbirdStatus};
use super::{UpExit, UpOutcome};

// docs/spikes.md S3: management answers PermissionDenied with these messages (source v0.84.1).
const PENDING: &str = "pending approval";
const BLOCKED: &str = "user is blocked";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Connected,
    Connecting,
    NeedsLogin,
    Pending,
    Blocked,
    LoginFailed,
    SessionExpired,
    Ambiguous,
}

pub fn classify(up: Option<&UpOutcome>, status: &NetbirdStatus) -> Signal {
    if status.daemon_status == DaemonStatus::Connected {
        return Signal::Connected;
    }
    let mut text = status.management_error.to_lowercase();
    if let Some(up) = up {
        text.push('\n');
        text.push_str(&up.output_tail.to_lowercase());
    }
    // A pending user is also marked blocked in the store (S2), but management reports it as pending.
    if text.contains(PENDING) {
        return Signal::Pending;
    }
    if text.contains(BLOCKED) {
        return Signal::Blocked;
    }
    match status.daemon_status {
        DaemonStatus::LoginFailed => return Signal::LoginFailed,
        DaemonStatus::SessionExpired => return Signal::SessionExpired,
        DaemonStatus::Connecting => return Signal::Connecting,
        _ => {}
    }
    let up_finished = up.is_some_and(|u| u.exit != UpExit::Running);
    if up_finished { Signal::Ambiguous } else { Signal::NeedsLogin }
}
