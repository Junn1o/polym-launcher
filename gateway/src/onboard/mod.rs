mod approve;
mod health;
mod password;
mod pending;

use axum::Router;
use axum::routing::{get, post};

use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health))
        .route("/pending", get(pending::list))
        .route("/approve", post(approve::approve))
        .route("/password/reset", post(password::reset))
}
