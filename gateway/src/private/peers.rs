use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::{ApiJson, ApiResult};
use crate::identity::Caller;
use crate::state::AppState;

/// Online peers that belong to a user, except the calling machine.
pub async fn list(State(state): State<AppState>, caller: Caller) -> ApiResult<Json<Value>> {
    let snapshot = state.identity.snapshot().await?;
    let mut out: Vec<Value> = snapshot
        .peers
        .iter()
        .filter(|p| p.connected && p.id != caller.peer.id)
        .filter_map(|p| {
            let user = snapshot.users.get(p.owner()?)?;
            if user.is_service_user {
                return None;
            }
            Some(json!({
                "peer_id": p.id,
                "peer_name": p.name,
                "user_name": user.name,
                "email": user.email,
                "ip": p.ip,
                "receiving": state.presence.is_receiving(&p.id),
            }))
        })
        .collect();
    out.sort_by(|a, b| a["peer_name"].as_str().cmp(&b["peer_name"].as_str()));
    Ok(Json(Value::Array(out)))
}

#[derive(Deserialize)]
pub struct PresenceRequest {
    receiving: bool,
}

pub async fn presence(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(req): ApiJson<PresenceRequest>,
) -> Json<Value> {
    state.presence.report(&caller.peer.id, req.receiving);
    Json(json!({ "ok": true }))
}
