use axum::Json;
use axum::extract::State;

use crate::error::ApiResult;
use crate::pending::{self, PendingUser};
use crate::state::AppState;

pub async fn list(State(state): State<AppState>) -> ApiResult<Json<Vec<PendingUser>>> {
    let users = state.netbird.list_users().await?;
    Ok(Json(pending::list(&state.db, users.iter()).await?))
}
