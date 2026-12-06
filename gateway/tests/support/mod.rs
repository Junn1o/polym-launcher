#![allow(dead_code)]

pub mod mock_netbird;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use polym_gateway::config::Config;
use polym_gateway::error::ApiError;
use polym_gateway::password::PasswordSetter;
use polym_gateway::recovery::Recovery;
use polym_gateway::secrets::Redacted;
use polym_gateway::state::AppState;
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;
use wiremock::MockServer;

pub const SMB_PASSWORD: &str = "Smb-Shared-Pass-123";
pub const PROXY_IP: [u8; 4] = [172, 30, 0, 10];

#[derive(Default)]
pub struct StubSetter {
    pub calls: Mutex<Vec<(String, String)>>,
    pub fail: std::sync::atomic::AtomicBool,
}

#[async_trait]
impl PasswordSetter for StubSetter {
    async fn set_password(&self, email: &str, password: &Redacted) -> Result<(), ApiError> {
        if self.fail.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(ApiError::upstream());
        }
        self.calls.lock().unwrap().push((email.to_string(), password.expose().to_string()));
        Ok(())
    }
}

pub struct TestEnv {
    pub server: MockServer,
    pub state: AppState,
    pub setter: Arc<StubSetter>,
    pub dir: TempDir,
}

impl TestEnv {
    pub async fn new() -> Self {
        Self::with_recovery(Recovery::default()).await
    }

    pub async fn with_recovery(recovery: Recovery) -> Self {
        let server = mock_netbird::start().await;
        Self::with_server(server, recovery).await
    }

    pub async fn with_server(server: MockServer, recovery: Recovery) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let pat = dir.path().join("pat");
        let smb = dir.path().join("smb-password");
        let release = dir.path().join("release");
        std::fs::create_dir_all(&release).unwrap();
        write_secret(&pat, mock_netbird::TEST_PAT);
        write_secret(&smb, SMB_PASSWORD);
        let config = Config::parse(&format!(
            r#"
domain = "vpn.example.test"
netbird_api = "{api}"
pat_file = '{pat}'
smb_password_file = '{smb}'
smb_user = "polym"
onboard_listen = "127.0.0.1:0"
trusted_proxy = "172.30.0.10"
private_listen = "127.0.0.1:0"
server_wt0_ip = "100.89.253.110"
netbird_container = "netbird-server"
release_dir = '{release}'
tool_config = '{tool}'
db_path = ':memory:'
netbird_range = "100.64.0.0/10"
"#,
            api = server.uri(),
            pat = pat.display(),
            smb = smb.display(),
            release = release.display(),
            tool = dir.path().join("launcher.toml").display(),
        ))
        .unwrap();
        let db = polym_gateway::db::open_memory().await.unwrap();
        let setter = Arc::new(StubSetter::default());
        let state = AppState::new(config, db, setter.clone(), recovery).unwrap();
        Self { server, state, setter, dir }
    }

    pub fn onboard(&self) -> Router {
        polym_gateway::app::onboard_router(self.state.clone())
    }

    pub fn private(&self) -> Router {
        polym_gateway::app::private_router(self.state.clone())
    }

    pub async fn audit_rows(&self) -> Vec<(String, Option<String>, Option<String>, String)> {
        sqlx::query_as("SELECT action, target_user_id, source_ip, result FROM audit ORDER BY id")
            .fetch_all(&self.state.db)
            .await
            .unwrap()
    }
}

fn write_secret(path: &std::path::Path, value: &str) {
    std::fs::write(path, value).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o640)).unwrap();
    }
}

pub struct Resp {
    pub status: StatusCode,
    pub headers: axum::http::HeaderMap,
    pub body: Vec<u8>,
}

impl Resp {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }

    pub fn code(&self) -> String {
        self.json()["error"]["code"].as_str().unwrap_or_default().to_string()
    }
}

pub async fn call(router: &Router, from: [u8; 4], req: Request<Body>) -> Resp {
    let mut req = req;
    req.extensions_mut().insert(ConnectInfo(SocketAddr::from((from, 40000))));
    let resp = router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let body = resp.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp { status, headers, body }
}

pub fn get(uri: &str) -> Request<Body> {
    Request::builder().method("GET").uri(uri).body(Body::empty()).unwrap()
}

pub fn post_json(method: &str, uri: &str, body: &Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(body).unwrap()))
        .unwrap()
}

pub fn fast_recovery(concurrency: usize, wait_ms: u64) -> Recovery {
    Recovery::new(concurrency, Duration::from_millis(wait_ms))
}
