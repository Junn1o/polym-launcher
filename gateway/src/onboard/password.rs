use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::audit::Action;
use crate::clientip::OnboardClientIp;
use crate::error::{ApiError, ApiJson, ApiResult};
use crate::password;
use crate::recovery;
use crate::reset;
use crate::secrets::Redacted;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct ResetRequest {
    email: String,
    device_id: String,
    recovery_key: Redacted,
    new_password: Redacted,
}

pub async fn reset(
    State(state): State<AppState>,
    OnboardClientIp(ip): OnboardClientIp,
    ApiJson(req): ApiJson<ResetRequest>,
) -> ApiResult<Json<Value>> {
    let email = req.email.trim();
    if !password::valid_email(email) {
        return Err(ApiError::bad_request("Email không hợp lệ"));
    }
    let device_id = recovery::parse_device_id(&req.device_id)
        .ok_or_else(|| ApiError::bad_request("device_id không hợp lệ"))?;
    if !recovery::valid_key_format(req.recovery_key.expose()) {
        return Err(ApiError::bad_request("Recovery key không đúng định dạng"));
    }
    password::check_policy(req.new_password.expose())?;

    let (target, result) = run(&state, email, &device_id, &req.recovery_key, &req.new_password).await;
    reset::record(&state, Action::PasswordResetOnboard, target.as_deref(), ip, &result).await;
    result?;
    Ok(Json(json!({ "ok": true })))
}

async fn run(
    state: &AppState,
    email: &str,
    device_id: &str,
    key: &Redacted,
    new_password: &Redacted,
) -> (Option<String>, ApiResult<()>) {
    let snapshot = match state.identity.snapshot().await {
        Ok(s) => s,
        Err(e) => return (None, Err(e)),
    };
    let user = snapshot.user_by_email(email).cloned();
    let target = user.as_ref().map(|u| u.id.clone());
    let matched = state.recovery.check(&state.db, target.as_deref(), device_id, key.expose()).await;
    let user = match (matched, user) {
        (Err(e), _) => return (target, Err(e)),
        (Ok(true), Some(user)) => user,
        _ => return (target, Err(ApiError::invalid_key())),
    };
    let result = reset::apply(state, &user, new_password).await;
    (target, result)
}
