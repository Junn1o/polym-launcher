use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::audit::{self, Action};
use crate::error::{ApiError, ApiJson, ApiResult, ErrorCode};
use crate::identity::Caller;
use crate::netbird::PeerUpdate;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct RenameRequest {
    name: String,
}

// data-model.md, peer name rule: ^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$ after lowercasing.
pub fn normalize_name(raw: &str) -> Option<String> {
    let name = raw.trim().to_ascii_lowercase();
    let b = name.as_bytes();
    let edge_ok = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    let ok = !b.is_empty()
        && b.len() <= 63
        && edge_ok(b[0])
        && edge_ok(b[b.len() - 1])
        && b.iter().all(|&c| edge_ok(c) || c == b'-');
    ok.then_some(name)
}

pub async fn rename(
    State(state): State<AppState>,
    caller: Caller,
    ApiJson(req): ApiJson<RenameRequest>,
) -> ApiResult<Json<Value>> {
    let name = normalize_name(&req.name).ok_or_else(|| {
        ApiError::bad_request("Tên máy chỉ gồm chữ thường, số, dấu gạch ngang, tối đa 63 ký tự")
    })?;
    let result = run(&state, &caller, &name).await;
    let outcome = match &result {
        Ok(()) => "ok",
        Err(e) => e.code.as_str(),
    };
    audit::record(&state.db, Action::PeerRename, Some(&caller.user.id), Some(caller.ip), outcome).await;
    result?;
    Ok(Json(json!({ "ok": true, "name": name })))
}

async fn run(state: &AppState, caller: &Caller, name: &str) -> ApiResult<()> {
    // Research R4: read the current flags, check names on a fresh snapshot, then write back with the old flags.
    let peer = state.netbird.get_peer(&caller.peer.id).await?;
    state.identity.invalidate().await;
    let snapshot = state.identity.snapshot().await?;
    if snapshot.peers.iter().any(|p| p.id != peer.id && p.name.eq_ignore_ascii_case(name)) {
        return Err(ApiError::new(ErrorCode::NameTaken, "Tên máy đã có người dùng"));
    }
    state.netbird.update_peer(&peer.id, &PeerUpdate::rename(&peer, name.to_string())).await?;
    state.identity.invalidate().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::normalize_name;

    #[test]
    fn name_rule() {
        assert_eq!(normalize_name("May-Ke-Toan-An").as_deref(), Some("may-ke-toan-an"));
        assert_eq!(normalize_name("a").as_deref(), Some("a"));
        assert!(normalize_name(&"a".repeat(63)).is_some());
        for bad in ["", "-a", "a-", "máy", "a b", "a_b", "a.b"] {
            assert!(normalize_name(bad).is_none(), "{bad}");
        }
        assert!(normalize_name(&"a".repeat(64)).is_none());
    }
}
