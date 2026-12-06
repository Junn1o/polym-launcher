// Shared password reset flow for the onboard and private paths:
// format -> policy -> [recovery key] -> role -> idp -> wrapper (contracts/onboard-api.md).

use std::net::IpAddr;

use crate::audit::{self, Action};
use crate::error::{ApiError, ApiResult};
use crate::netbird::{Idp, User};
use crate::password;
use crate::secrets::Redacted;
use crate::state::AppState;

/// Only local, non-privileged accounts may reset their password or hold a recovery key.
pub fn eligible(user: &User) -> ApiResult<()> {
    if user.is_privileged() {
        return Err(ApiError::admin_forbidden());
    }
    if !matches!(user.idp(), Idp::Local) {
        return Err(ApiError::not_local());
    }
    Ok(())
}

pub async fn apply(state: &AppState, user: &User, new_password: &Redacted) -> ApiResult<()> {
    eligible(user)?;
    if !password::valid_email(&user.email) {
        tracing::error!(user_id = %user.id, "email của user không qua được kiểm tra của wrapper");
        return Err(ApiError::upstream());
    }
    state.setter.set_password(&user.email, new_password).await
}

pub async fn record<T>(
    state: &AppState,
    action: Action,
    target: Option<&str>,
    ip: IpAddr,
    result: &ApiResult<T>,
) {
    let outcome = match result {
        Ok(_) => "ok",
        Err(e) => e.code.as_str(),
    };
    audit::record(&state.db, action, target, Some(ip), outcome).await;
}
