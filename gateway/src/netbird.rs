use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::ApiError;
use crate::secrets::{SecretError, read_secret};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Idp {
    Local,
    Google,
    Other,
}

#[derive(Debug, Clone, Deserialize)]
pub struct User {
    pub id: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub is_service_user: bool,
    #[serde(default)]
    pub is_blocked: bool,
    #[serde(default)]
    pub pending_approval: bool,
    #[serde(default)]
    pub idp_id: Option<String>,
    #[serde(default)]
    pub last_login: Option<String>,
}

impl User {
    // Research R2: anything that is not exactly the local connector is treated as non-local.
    pub fn idp(&self) -> Idp {
        match self.idp_id.as_deref() {
            Some("local") => Idp::Local,
            Some(id) if id.starts_with("google") => Idp::Google,
            _ => Idp::Other,
        }
    }

    pub fn is_privileged(&self) -> bool {
        matches!(self.role.as_str(), "owner" | "admin")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Peer {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub ip: String,
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub dns_label: String,
    #[serde(default)]
    pub connected: bool,
    #[serde(default)]
    pub ssh_enabled: bool,
    #[serde(default)]
    pub login_expiration_enabled: bool,
    #[serde(default)]
    pub inactivity_expiration_enabled: bool,
    #[serde(default)]
    pub approval_required: Option<bool>,
}

impl Peer {
    pub fn owner(&self) -> Option<&str> {
        self.user_id.as_deref().filter(|u| !u.is_empty())
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PeerUpdate {
    pub name: String,
    pub ssh_enabled: bool,
    pub login_expiration_enabled: bool,
    pub inactivity_expiration_enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_required: Option<bool>,
}

impl PeerUpdate {
    pub fn rename(peer: &Peer, name: String) -> Self {
        Self {
            name,
            ssh_enabled: peer.ssh_enabled,
            login_expiration_enabled: peer.login_expiration_enabled,
            inactivity_expiration_enabled: peer.inactivity_expiration_enabled,
            approval_required: peer.approval_required,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct InviteRequest {
    pub email: String,
    pub name: String,
    pub role: String,
    pub auto_groups: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InviteResponse {
    pub invite_token: String,
    #[serde(default)]
    pub invite_expires_at: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum NetbirdError {
    #[error("PAT: {0}")]
    Pat(#[from] SecretError),
    #[error("gọi NetBird thất bại: {0}")]
    Http(#[from] reqwest::Error),
    #[error("NetBird trả {status}: {body}")]
    Status { status: u16, body: String },
}

impl NetbirdError {
    pub fn is_client_error(&self) -> bool {
        matches!(self, Self::Status { status, .. } if (400..500).contains(status))
    }
}

impl From<NetbirdError> for ApiError {
    fn from(e: NetbirdError) -> Self {
        tracing::warn!(error = %e, "NetBird API lỗi");
        ApiError::upstream()
    }
}

pub struct NetbirdClient {
    http: reqwest::Client,
    base: String,
    pat_file: PathBuf,
    upstream_ok: Arc<AtomicBool>,
}

impl NetbirdClient {
    pub fn new(base: &str, pat_file: PathBuf) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(10)).build()?;
        Ok(Self {
            http,
            base: base.trim_end_matches('/').to_string(),
            pat_file,
            upstream_ok: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn upstream_ok(&self) -> bool {
        self.upstream_ok.load(Ordering::Relaxed)
    }

    async fn send<B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<reqwest::Response, NetbirdError> {
        let result = self.send_inner(method, path, body).await;
        let ok = match &result {
            Ok(_) => true,
            Err(NetbirdError::Status { status, .. }) => *status < 500 && *status != 401 && *status != 403,
            Err(_) => false,
        };
        self.upstream_ok.store(ok, Ordering::Relaxed);
        result
    }

    async fn send_inner<B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<reqwest::Response, NetbirdError> {
        let pat = read_secret(&self.pat_file)?;
        let mut req = self
            .http
            .request(method, format!("{}{}", self.base, path))
            .header("Authorization", format!("Token {}", pat.expose()))
            .header("Accept", "application/json");
        if let Some(b) = body {
            req = req.json(b);
        }
        let resp = req.send().await?;
        if resp.status().is_success() {
            return Ok(resp);
        }
        let status = resp.status().as_u16();
        let mut body = resp.text().await.unwrap_or_default();
        body.truncate(300);
        Err(NetbirdError::Status { status, body })
    }

    pub async fn list_users(&self) -> Result<Vec<User>, NetbirdError> {
        Ok(self.send::<()>(Method::GET, "/api/users", None).await?.json().await?)
    }

    pub async fn approve_user(&self, user_id: &str) -> Result<(), NetbirdError> {
        self.send::<()>(Method::POST, &format!("/api/users/{}/approve", enc(user_id)), None).await?;
        Ok(())
    }

    pub async fn list_peers(&self) -> Result<Vec<Peer>, NetbirdError> {
        Ok(self.send::<()>(Method::GET, "/api/peers", None).await?.json().await?)
    }

    pub async fn get_peer(&self, peer_id: &str) -> Result<Peer, NetbirdError> {
        Ok(self.send::<()>(Method::GET, &format!("/api/peers/{}", enc(peer_id)), None).await?.json().await?)
    }

    pub async fn update_peer(&self, peer_id: &str, update: &PeerUpdate) -> Result<(), NetbirdError> {
        self.send(Method::PUT, &format!("/api/peers/{}", enc(peer_id)), Some(update)).await?;
        Ok(())
    }

    pub async fn create_invite(&self, req: &InviteRequest) -> Result<InviteResponse, NetbirdError> {
        Ok(self.send(Method::POST, "/api/users/invites", Some(req)).await?.json().await?)
    }
}

fn enc(segment: &str) -> String {
    segment
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(idp: Option<&str>, role: &str) -> User {
        User {
            id: "u".into(),
            email: String::new(),
            name: String::new(),
            role: role.into(),
            is_service_user: false,
            is_blocked: false,
            pending_approval: false,
            idp_id: idp.map(Into::into),
            last_login: None,
        }
    }

    #[test]
    fn idp_mapping_is_fail_safe() {
        assert_eq!(user(Some("local"), "user").idp(), Idp::Local);
        assert_eq!(user(Some("google-dcafv70brh8s738mq5rg"), "user").idp(), Idp::Google);
        assert_eq!(user(Some(""), "user").idp(), Idp::Other);
        assert_eq!(user(None, "user").idp(), Idp::Other);
        assert_eq!(user(Some("Local"), "user").idp(), Idp::Other);
    }

    #[test]
    fn privileged_roles() {
        assert!(user(None, "owner").is_privileged());
        assert!(user(None, "admin").is_privileged());
        assert!(!user(None, "user").is_privileged());
    }

    #[test]
    fn path_segment_encoded() {
        assert_eq!(enc("ChUx/..?a"), "ChUx%2F..%3Fa");
    }
}
