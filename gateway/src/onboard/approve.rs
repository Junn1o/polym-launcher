use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::audit::{self, Action};
use crate::clientip::OnboardClientIp;
use crate::error::{ApiError, ApiJson, ApiResult, ErrorCode};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct ApproveRequest {
    user_id: String,
}

enum Lookup {
    Pending,
    Active,
    Missing,
}

async fn lookup(state: &AppState, user_id: &str) -> ApiResult<Lookup> {
    let users = state.netbird.list_users().await?;
    Ok(match users.iter().find(|u| u.id == user_id && !u.is_service_user) {
        Some(u) if u.pending_approval => Lookup::Pending,
        Some(_) => Lookup::Active,
        None => Lookup::Missing,
    })
}

fn not_pending() -> ApiError {
    ApiError::new(ErrorCode::NotPending, "Tài khoản không còn chờ duyệt")
}

pub async fn approve(
    State(state): State<AppState>,
    OnboardClientIp(ip): OnboardClientIp,
    ApiJson(req): ApiJson<ApproveRequest>,
) -> ApiResult<Json<Value>> {
    let user_id = req.user_id.trim().to_string();
    if user_id.is_empty() || user_id.len() > 256 {
        return Err(ApiError::bad_request("user_id không hợp lệ"));
    }

    let lock =
        state.approve_locks.entry(user_id.clone()).or_insert_with(|| Arc::new(Default::default())).clone();
    let result = {
        let _held = lock.lock().await;
        do_approve(&state, &user_id).await
    };
    drop(lock);
    state.approve_locks.remove_if(&user_id, |_, l| Arc::strong_count(l) == 1);

    let outcome = match &result {
        Ok(()) => "ok",
        Err(e) => e.code.as_str(),
    };
    if !matches!(&result, Err(e) if e.code == ErrorCode::NotFound) {
        audit::record(&state.db, Action::Approve, Some(&user_id), Some(ip), outcome).await;
    }
    result?;
    state.identity.invalidate().await;
    Ok(Json(json!({ "ok": true })))
}

async fn do_approve(state: &AppState, user_id: &str) -> ApiResult<()> {
    match lookup(state, user_id).await? {
        Lookup::Missing => return Err(ApiError::not_found("Không tìm thấy tài khoản")),
        Lookup::Active => return Err(not_pending()),
        Lookup::Pending => {}
    }
    match state.netbird.approve_user(user_id).await {
        Ok(()) => Ok(()),
        Err(e) if e.is_client_error() => match lookup(state, user_id).await? {
            Lookup::Active => Err(not_pending()),
            _ => Err(e.into()),
        },
        Err(e) => Err(e.into()),
    }
}
