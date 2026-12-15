mod me;
mod password;
mod peer_name;
mod peers;
mod recovery;
mod release;
mod smb;

use axum::Router;
use axum::routing::{get, post, put};

use crate::state::AppState;

pub use peer_name::normalize_name;
pub use release::valid_file_name;
pub(crate) use release::{MANIFEST, serve};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/me", get(me::me))
        .route("/smb-credential", get(smb::credential))
        .route("/recovery/enroll", post(recovery::enroll))
        .route("/password/reset", post(password::reset))
        .route("/peers", get(peers::list))
        .route("/presence", post(peers::presence))
        .route("/users", get(peers::users))
        .route("/peer-name", put(peer_name::rename))
        .route("/release", get(release::manifest))
        .route("/release/{file}", get(release::file))
}
