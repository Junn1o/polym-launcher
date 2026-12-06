use std::net::IpAddr;

use sqlx::SqlitePool;

use crate::db::now_rfc3339;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Approve,
    PasswordResetPrivate,
    PasswordResetOnboard,
    RecoveryEnroll,
    RecoveryRevoke,
    PeerRename,
    SmbRotate,
}

impl Action {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::PasswordResetPrivate => "password_reset_private",
            Self::PasswordResetOnboard => "password_reset_onboard",
            Self::RecoveryEnroll => "recovery_enroll",
            Self::RecoveryRevoke => "recovery_revoke",
            Self::PeerRename => "peer_rename",
            Self::SmbRotate => "smb_rotate",
        }
    }
}

pub async fn record(
    pool: &SqlitePool,
    action: Action,
    target_user_id: Option<&str>,
    source_ip: Option<IpAddr>,
    result: &str,
) {
    let ip = source_ip.map(|i| i.to_string());
    tracing::info!(
        target: "audit",
        action = action.as_str(),
        target_user_id = target_user_id.unwrap_or(""),
        source_ip = ip.as_deref().unwrap_or(""),
        result,
        "audit"
    );
    let r = sqlx::query("INSERT INTO audit (at, action, target_user_id, source_ip, result) VALUES (?, ?, ?, ?, ?)")
        .bind(now_rfc3339())
        .bind(action.as_str())
        .bind(target_user_id)
        .bind(ip)
        .bind(result)
        .execute(pool)
        .await;
    if let Err(e) = r {
        tracing::warn!(error = %e, action = action.as_str(), "không ghi được audit vào DB");
    }
}
