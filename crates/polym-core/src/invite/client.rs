use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::error::LauncherError;
use crate::secret::{InviteToken, Secret};

const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Invite {
    pub email: String,
    pub name: String,
    pub invited_by: String,
    pub expires_at: String,
}

#[derive(Deserialize)]
struct WireInvite {
    email: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    invited_by: String,
    expires_at: String,
    valid: bool,
}

#[derive(Deserialize, Default)]
struct WireMessage {
    #[serde(default)]
    message: String,
}

#[derive(Deserialize, Default)]
struct WireAccept {
    #[serde(default)]
    success: bool,
}

#[async_trait]
pub trait Invites: Send + Sync {
    async fn lookup(&self, token: &InviteToken) -> Result<Invite, LauncherError>;
    async fn accept(&self, token: &InviteToken, password: &Secret) -> Result<(), LauncherError>;
}

pub struct InviteClient {
    http: reqwest::Client,
    base: String,
}

impl InviteClient {
    pub fn new(api_base: &str) -> Self {
        let http = reqwest::Client::builder().timeout(TIMEOUT).build().expect("reqwest client");
        Self { http, base: api_base.trim_end_matches('/').to_string() }
    }

    fn url(&self, token: &InviteToken, suffix: &str) -> String {
        format!("{}/api/users/invites/{}{suffix}", self.base, token.expose())
    }
}

// contracts/netbird-upstream.md §Dịch lỗi, in table order. Only the 422 "invalid invite token" row is verified
// against the real server (spike S1); the others fall back to SERVER_ERROR when NetBird words things differently.
fn map_error(status: u16, message: &str) -> LauncherError {
    let m = message.to_lowercase();
    if (status == 422 && m.contains("invalid invite token")) || status == 404 {
        LauncherError::InviteInvalid
    } else if m.contains("expired") {
        LauncherError::InviteExpired
    } else if m.contains("already exists") || m.contains("already registered") {
        LauncherError::EmailTaken
    } else if (status == 400 || status == 422) && m.contains("password") {
        LauncherError::WeakPassword
    } else {
        LauncherError::ServerError
    }
}

async fn error_from(resp: reqwest::Response, token: &InviteToken, step: &str) -> LauncherError {
    let status = resp.status().as_u16();
    let body: WireMessage = resp.json().await.unwrap_or_default();
    let err = map_error(status, &body.message);
    tracing::warn!(step, token = %token, status, message = %body.message, code = err.code(), "lời mời bị từ chối");
    err
}

#[async_trait]
impl Invites for InviteClient {
    async fn lookup(&self, token: &InviteToken) -> Result<Invite, LauncherError> {
        let resp = self.http.get(self.url(token, "")).send().await.map_err(|e| {
            // The request URL carries the full token, so it never goes into the log.
            let e = e.without_url();
            tracing::warn!(token = %token, error = %e, "không tra được lời mời");
            LauncherError::from_reqwest(&e)
        })?;
        if !resp.status().is_success() {
            return Err(error_from(resp, token, "tra lời mời").await);
        }
        let w: WireInvite = resp.json().await.map_err(|_| LauncherError::ServerError)?;
        let expired = OffsetDateTime::parse(&w.expires_at, &Rfc3339).map(|t| t <= OffsetDateTime::now_utc());
        if !w.valid || expired.unwrap_or(false) {
            tracing::info!(token = %token, "lời mời đã hết hạn");
            return Err(LauncherError::InviteExpired);
        }
        tracing::info!(token = %token, "đã tra lời mời");
        Ok(Invite { email: w.email, name: w.name, invited_by: w.invited_by, expires_at: w.expires_at })
    }

    async fn accept(&self, token: &InviteToken, password: &Secret) -> Result<(), LauncherError> {
        let body = serde_json::json!({ "password": password.expose() });
        let resp = self.http.post(self.url(token, "/accept")).json(&body).send().await.map_err(|e| {
            let e = e.without_url();
            tracing::warn!(token = %token, error = %e, "không gửi được yêu cầu tạo tài khoản");
            LauncherError::from_reqwest(&e)
        })?;
        drop(body);
        if !resp.status().is_success() {
            return Err(error_from(resp, token, "tạo tài khoản").await);
        }
        let w: WireAccept = resp.json().await.unwrap_or_default();
        if !w.success {
            tracing::warn!(token = %token, "máy chủ không xác nhận tạo tài khoản");
            return Err(LauncherError::ServerError);
        }
        tracing::info!(token = %token, "đã tạo tài khoản");
        Ok(())
    }
}
