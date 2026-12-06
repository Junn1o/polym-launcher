use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::audit::Action;
use crate::error::{ApiJson, ApiResult};
use crate::identity::Caller;
use crate::password;
use crate::reset;
use crate::secrets::Redacted;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct ResetRequest {
    new_password: Redacted,
}

pub async fn reset(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(req): ApiJson<ResetRequest>,
) -> ApiResult<Json<Value>> {
    password::check_policy(req.new_password.expose())?;
    let result = reset::apply(&state, &caller.user, &req.new_password).await;
    reset::record(&state, Action::PasswordResetPrivate, Some(&caller.user.id), caller.ip, &result).await;
    result?;
    Ok(Json(json!({ "ok": true })))
}
