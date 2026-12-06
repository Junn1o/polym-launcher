use axum::Json;
use axum::extract::State;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::error::{ApiError, ApiResult};
use crate::identity::Caller;
use crate::secrets;
use crate::state::AppState;

pub async fn credential(State(state): State<AppState>, _caller: Caller) -> ApiResult<Response> {
    let snapshot = state.identity.snapshot().await?;
    let host = snapshot
        .peer_by_ip(state.config.server_wt0_ip)
        .map(|p| p.dns_label.clone())
        .filter(|h| !h.is_empty())
        .ok_or_else(|| {
            tracing::error!(ip = %state.config.server_wt0_ip, "không thấy peer server trong NetBird");
            ApiError::upstream()
        })?;
    // Read on every request so smb-rotate takes effect without a restart (research R8).
    let password = secrets::read_secret(&state.config.smb_password_file).map_err(|e| {
        tracing::error!(error = %e, "không đọc được mật khẩu Samba");
        ApiError::internal()
    })?;
    // `ip` lets clients map the shares when NetBird DNS is off or overridden on their machine.
    let body = json!({
        "host": host,
        "ip": state.config.server_wt0_ip.to_string(),
        "user": state.config.smb_user,
        "password": password.expose(),
    });
    Ok(([(CACHE_CONTROL, "no-store")], Json(body)).into_response())
}
