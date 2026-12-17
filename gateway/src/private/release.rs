use std::path::Path;

use axum::body::Body;
use axum::extract::{Path as UrlPath, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::error::{ApiError, ApiResult, ErrorCode};
use crate::identity::Caller;
use crate::state::AppState;

pub const MANIFEST: &str = "manifest.json";

/// A release file name must be a single plain component (research R12).
pub fn valid_file_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && !name.contains(['/', '\\', ':', '\0'])
        && !name.contains("..")
        && !Path::new(name).is_absolute()
}

pub(crate) async fn serve(dir: &Path, name: &str, req: Request) -> ApiResult<Response> {
    let resp = ServeFile::new(dir.join(name)).oneshot(req).await.map_err(|_| ApiError::internal())?;
    if resp.status() == StatusCode::NOT_FOUND {
        return Err(ApiError::not_found("Không có file này"));
    }
    Ok(resp.map(Body::new))
}

pub async fn manifest(State(state): State<AppState>, _caller: Caller, req: Request) -> ApiResult<Response> {
    match serve(&state.config.release_dir, MANIFEST, req).await {
        Err(e) if e.code == ErrorCode::NotFound => Err(ApiError::not_found("Chưa có bản phát hành")),
        r => r,
    }
}

pub async fn file(
    State(state): State<AppState>,
    _caller: Caller,
    UrlPath(name): UrlPath<String>,
    req: Request,
) -> ApiResult<Response> {
    if !valid_file_name(&name) {
        return Err(ApiError::bad_request("Tên file không hợp lệ"));
    }
    serve(&state.config.release_dir, &name, req).await
}

#[cfg(test)]
mod tests {
    use super::valid_file_name;

    #[test]
    fn names() {
        assert!(valid_file_name("polym-launcher_0.2.0_x64-setup.exe"));
        assert!(valid_file_name("manifest.json"));
        for bad in ["", ".", "..", "../x", "a/b", "a\\b", "/etc/passwd", "C:x", "a..b"] {
            assert!(!valid_file_name(bad), "{bad}");
        }
    }
}
