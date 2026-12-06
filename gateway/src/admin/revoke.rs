use serde_json::json;
use sqlx::SqlitePool;

use super::{AdminError, AdminResult, Report};
use crate::audit::{self, Action};
use crate::password;
use crate::recovery;

pub async fn run(db: &SqlitePool, email: &str) -> AdminResult {
    let email = email.trim();
    if !password::valid_email(email) {
        return Err(AdminError::Usage(format!("email không hợp lệ: {email}")));
    }
    let n = recovery::revoke_by_email(db, email).await?;
    audit::record(db, Action::RecoveryRevoke, None, None, &format!("ok revoked={n}")).await;
    Ok(Report { text: format!("Đã thu hồi {n} khoá"), json: json!({ "revoked": n }) })
}
