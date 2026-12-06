// polym-admin commands (contracts/polym-admin-cli.md). Each returns a Report printed by the binary.

pub mod invite;
pub mod list_pending;
pub mod revoke;
pub mod smb_rotate;
pub mod validate_tools;

use std::path::Path;

use serde_json::Value;

use crate::netbird::NetbirdError;

#[derive(Debug, thiserror::Error)]
pub enum AdminError {
    #[error("{0}")]
    Business(String),
    #[error("{0}")]
    Usage(String),
    #[error("{0}")]
    Upstream(String),
}

impl AdminError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Business(_) => 1,
            Self::Usage(_) => 2,
            Self::Upstream(_) => 3,
        }
    }
}

impl From<NetbirdError> for AdminError {
    fn from(e: NetbirdError) -> Self {
        if e.is_client_error() {
            Self::Business(format!("NetBird từ chối yêu cầu: {e}"))
        } else {
            Self::Upstream(format!("NetBird không phản hồi: {e}"))
        }
    }
}

impl From<sqlx::Error> for AdminError {
    fn from(e: sqlx::Error) -> Self {
        Self::Business(format!("lỗi cơ sở dữ liệu: {e}"))
    }
}

#[derive(Debug)]
pub struct Report {
    pub text: String,
    pub json: Value,
}

pub type AdminResult = Result<Report, AdminError>;

pub const GATEWAY_USER: &str = "polym-gw";

/// Research R17: files created by a root-run polym-admin must go back to the gateway user.
pub fn fix_db_owner(db_path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        if !nix::unistd::geteuid().is_root() {
            return;
        }
        let user = match nix::unistd::User::from_name(GATEWAY_USER) {
            Ok(Some(u)) => u,
            _ => {
                eprintln!(
                    "cảnh báo: không thấy user {GATEWAY_USER}, giữ nguyên chủ sở hữu {}",
                    db_path.display()
                );
                return;
            }
        };
        for suffix in ["", "-wal", "-shm"] {
            let p = std::path::PathBuf::from(format!("{}{suffix}", db_path.display()));
            if !p.exists() {
                continue;
            }
            if let Err(e) = nix::unistd::chown(&p, Some(user.uid), Some(user.gid)) {
                eprintln!("cảnh báo: không chown được {}: {e}", p.display());
            }
            let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
        }
    }
    #[cfg(not(unix))]
    let _ = db_path;
}
