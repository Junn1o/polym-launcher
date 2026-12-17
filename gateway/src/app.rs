use axum::Router;
use axum::extract::DefaultBodyLimit;
use tower_http::trace::TraceLayer;

use crate::state::AppState;

pub const ONBOARD_PREFIX: &str = "/polym/onboard";
pub const ONBOARD_BODY_LIMIT: usize = 16 * 1024;
pub const PRIVATE_BODY_LIMIT: usize = 64 * 1024;

pub fn onboard_router(state: AppState) -> Router {
    Router::new()
        .nest(ONBOARD_PREFIX, crate::onboard::routes())
        .merge(crate::download::routes())
        .layer(DefaultBodyLimit::max(ONBOARD_BODY_LIMIT))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub fn private_router(state: AppState) -> Router {
    crate::private::routes()
        .layer(DefaultBodyLimit::max(PRIVATE_BODY_LIMIT))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
