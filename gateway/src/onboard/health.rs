use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

use crate::state::AppState;

pub async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "upstream": if state.netbird.upstream_ok() { "ok" } else { "error" },
        "vpn_ip": if state.vpn_ip_ok() { "ok" } else { "mismatch" },
    }))
}
