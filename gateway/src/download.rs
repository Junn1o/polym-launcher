use std::path::Path;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use serde_json::Value;

use crate::error::{ApiError, ApiResult};
use crate::private::{MANIFEST, serve, valid_file_name};
use crate::state::AppState;

pub const DOWNLOAD_PREFIX: &str = "/polym/download";
pub const NETBIRD_WINDOWS: &str = "https://pkgs.netbird.io/windows/msi/x64";
const NETBIRD_LINUX_DOCS: &str = "https://docs.netbird.io/get-started/install/linux";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(DOWNLOAD_PREFIX, get(page))
        .route(&format!("{DOWNLOAD_PREFIX}/"), get(page))
        .route(&format!("{DOWNLOAD_PREFIX}/windows"), get(windows))
        .route(&format!("{DOWNLOAD_PREFIX}/fedora"), get(fedora))
}

#[derive(Default)]
struct Latest {
    version: String,
    windows: Option<String>,
    fedora: Option<String>,
}

fn file_of(url: Option<&Value>) -> Option<String> {
    let name = url?.as_str()?.rsplit('/').next()?;
    valid_file_name(name).then(|| name.to_string())
}

async fn latest(dir: &Path) -> Option<Latest> {
    let bytes = tokio::fs::read(dir.join(MANIFEST)).await.ok()?;
    let m: Value = serde_json::from_slice(&bytes).ok()?;
    Some(Latest {
        version: m.get("version")?.as_str()?.to_string(),
        windows: file_of(m.pointer("/platforms/windows-x86_64/url")),
        fedora: file_of(m.pointer("/fedora/url")),
    })
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

async fn page(State(state): State<AppState>) -> Response {
    let l = latest(&state.config.release_dir).await.unwrap_or_default();
    let polym = match (&l.windows, &l.fedora) {
        (None, None) => "<p>Chưa có bản phát hành. Hãy liên hệ admin.</p>".to_string(),
        _ => {
            let mut s = format!("<p>Phiên bản {}</p><ul>", escape(&l.version));
            if l.windows.is_some() {
                s += &format!("<li><a href=\"{DOWNLOAD_PREFIX}/windows\">Tải Polym cho Windows</a></li>");
            }
            if l.fedora.is_some() {
                s += &format!("<li><a href=\"{DOWNLOAD_PREFIX}/fedora\">Tải Polym cho Fedora (RPM)</a></li>");
            }
            s + "</ul>"
        }
    };
    let html = format!(
        r#"<!doctype html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Cài Polym</title>
<style>
body {{ font: 15px/1.6 system-ui, sans-serif; max-width: 40rem; margin: 3rem auto; padding: 0 1.25rem; color: #111; }}
h1 {{ font-size: 1.5rem; margin: 0 0 1.5rem; }}
h2 {{ font-size: 1rem; margin: 2rem 0 .25rem; }}
a {{ color: inherit; }}
ul {{ padding-left: 1.25rem; }}
@media (prefers-color-scheme: dark) {{ body {{ background: #0a0a0a; color: #eee; }} }}
</style>
</head>
<body>
<h1>Cài Polym</h1>
<h2>1. Cài NetBird</h2>
<ul>
<li><a href="{NETBIRD_WINDOWS}">Tải NetBird cho Windows</a></li>
<li>Fedora: làm theo <a href="{NETBIRD_LINUX_DOCS}">hướng dẫn cài NetBird</a></li>
</ul>
<h2>2. Cài Polym</h2>
{polym}
<p>Nếu Windows báo "Windows protected your PC", bấm "More info" rồi "Run anyway".</p>
<h2>3. Mở Polym</h2>
<p>Có link mời từ admin: chọn "Đăng ký" rồi dán link. Dùng tài khoản Google: chọn "Đăng nhập".</p>
</body>
</html>
"#
    );
    ([(header::CACHE_CONTROL, "no-cache")], Html(html)).into_response()
}

async fn package(state: &AppState, pick: fn(Latest) -> Option<String>, req: Request) -> ApiResult<Response> {
    let name = latest(&state.config.release_dir)
        .await
        .and_then(pick)
        .ok_or_else(|| ApiError::not_found("Chưa có bản phát hành"))?;
    let mut resp = serve(&state.config.release_dir, &name, req).await?;
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{name}\""))
        .map_err(|_| ApiError::internal())?;
    resp.headers_mut().insert(header::CONTENT_DISPOSITION, disposition);
    Ok(resp)
}

async fn windows(State(state): State<AppState>, req: Request) -> ApiResult<Response> {
    package(&state, |l| l.windows, req).await
}

async fn fedora(State(state): State<AppState>, req: Request) -> ApiResult<Response> {
    package(&state, |l| l.fedora, req).await
}
