mod password;
mod recovery;

use axum::Router;
use axum::routing::post;

use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/recovery/enroll", post(recovery::enroll))
        .route("/password/reset", post(password::reset))
}
