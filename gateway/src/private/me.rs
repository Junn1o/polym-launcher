use axum::Json;
use serde_json::{Value, json};

use crate::identity::Caller;

pub async fn me(caller: Caller) -> Json<Value> {
    Json(json!({
        "user_id": caller.user.id,
        "email": caller.user.email,
        "name": caller.user.name,
        "role": caller.user.role,
        "idp": caller.user.idp(),
        "peer_id": caller.peer.id,
        "peer_name": caller.peer.name,
        "ip": caller.ip.to_string(),
    }))
}
