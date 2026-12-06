use axum::Json;
use axum::extract::State;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::audit::Action;
use crate::error::{ApiError, ApiJson, ApiResult};
use crate::identity::Caller;
use crate::recovery;
use crate::reset;
use crate::secrets::Redacted;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct EnrollRequest {
    device_id: String,
}

pub async fn enroll(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(req): ApiJson<EnrollRequest>,
) -> ApiResult<Response> {
    let device_id = recovery::parse_device_id(&req.device_id)
        .ok_or_else(|| ApiError::bad_request("device_id không hợp lệ"))?;
    let result = issue(&state, &caller, &device_id).await;
    reset::record(&state, Action::RecoveryEnroll, Some(&caller.user.id), caller.ip, &result).await;
    let key = result?;
    Ok(([(CACHE_CONTROL, "no-store")], Json(json!({ "recovery_key": key.expose() }))).into_response())
}

async fn issue(state: &AppState, caller: &Caller, device_id: &str) -> ApiResult<Redacted> {
    reset::eligible(&caller.user)?;
    let key = recovery::generate_key();
    state.recovery.enroll(&state.db, &caller.user.id, &caller.user.email, device_id, key.expose()).await?;
    Ok(key)
}
