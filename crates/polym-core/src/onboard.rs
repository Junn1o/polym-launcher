use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::error::LauncherError;
use crate::private::RESET_TIMEOUT;
use crate::secret::Secret;

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Idp {
    Google,
    Local,
    #[serde(other)]
    Other,
}

impl Idp {
    pub(crate) fn from_wire(s: &str) -> Self {
        match s {
            "google" => Self::Google,
            "local" => Self::Local,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PendingAccount {
    pub id: String,
    pub name: String,
    pub email: String,
    pub idp: Idp,
    pub registered_at_estimate: String,
}

#[derive(Deserialize)]
struct WirePending {
    id: String,
    name: String,
    email: String,
    idp: String,
    registered_at_estimate: String,
}

#[derive(Deserialize, Default)]
struct WireError {
    #[serde(default)]
    error: WireErrorBody,
}

#[derive(Deserialize, Default)]
struct WireErrorBody {
    #[serde(default)]
    code: String,
}

// Maps a gateway error body (`{"error":{"code"}}`) to the launcher's codes; shared by onboard and private.
pub(crate) async fn error_from(resp: reqwest::Response) -> LauncherError {
    let status = resp.status();
    let body: WireError = resp.json().await.unwrap_or_default();
    let err = match body.error.code.as_str() {
        "NOT_PENDING" => LauncherError::ApproveNotPending,
        "NOT_FOUND" => LauncherError::ApproveNotFound,
        "UPSTREAM_UNAVAILABLE" => LauncherError::UpstreamUnavailable,
        "WEAK_PASSWORD" => LauncherError::WeakPassword,
        "INVALID_KEY" => LauncherError::InvalidKey,
        "ADMIN_RESET_FORBIDDEN" => LauncherError::AdminResetForbidden,
        "NOT_LOCAL_USER" => LauncherError::NotLocalUser,
        "UNKNOWN_PEER" => LauncherError::UnknownPeer,
        "NAME_TAKEN" => LauncherError::NameTaken,
        _ => LauncherError::ServerError,
    };
    tracing::warn!(status = status.as_u16(), code = %body.error.code, "gateway trả lỗi");
    err
}

#[async_trait]
pub trait Onboard: Send + Sync {
    async fn pending(&self) -> Result<Vec<PendingAccount>, LauncherError>;
    async fn approve(&self, user_id: &str) -> Result<(), LauncherError>;
    async fn password_reset(
        &self,
        email: &str,
        device_id: &str,
        recovery_key: &Secret,
        new_password: &Secret,
    ) -> Result<(), LauncherError>;
}

pub struct OnboardClient {
    http: reqwest::Client,
    base: String,
}

impl OnboardClient {
    pub fn new(base: &str) -> Self {
        let http = reqwest::Client::builder().timeout(TIMEOUT).build().expect("reqwest client");
        Self { http, base: base.trim_end_matches('/').to_string() }
    }
}

fn parse_row(v: serde_json::Value) -> Option<PendingAccount> {
    let w: WirePending = match serde_json::from_value(v) {
        Ok(w) => w,
        Err(e) => {
            tracing::warn!(error = %e, "bỏ qua một dòng chờ duyệt thiếu trường");
            return None;
        }
    };
    if OffsetDateTime::parse(&w.registered_at_estimate, &Rfc3339).is_err() {
        tracing::warn!(id = %w.id, "bỏ qua một dòng chờ duyệt có thời điểm sai");
        return None;
    }
    Some(PendingAccount {
        id: w.id,
        name: w.name,
        email: w.email,
        idp: Idp::from_wire(&w.idp),
        registered_at_estimate: w.registered_at_estimate,
    })
}

#[async_trait]
impl Onboard for OnboardClient {
    async fn pending(&self) -> Result<Vec<PendingAccount>, LauncherError> {
        let resp = self
            .http
            .get(format!("{}/pending", self.base))
            .send()
            .await
            .map_err(|e| LauncherError::from_reqwest(&e))?;
        if !resp.status().is_success() {
            return Err(error_from(resp).await);
        }
        let rows: Vec<serde_json::Value> = resp.json().await.map_err(|_| LauncherError::ServerError)?;
        let list: Vec<_> = rows.into_iter().filter_map(parse_row).collect();
        tracing::info!(count = list.len(), "đã tải danh sách chờ duyệt");
        Ok(list)
    }

    async fn approve(&self, user_id: &str) -> Result<(), LauncherError> {
        let resp = self
            .http
            .post(format!("{}/approve", self.base))
            .json(&serde_json::json!({ "user_id": user_id }))
            .send()
            .await
            .map_err(|e| LauncherError::from_reqwest(&e))?;
        if !resp.status().is_success() {
            return Err(error_from(resp).await);
        }
        tracing::info!(user_id, "đã duyệt tài khoản");
        Ok(())
    }

    async fn password_reset(
        &self,
        email: &str,
        device_id: &str,
        recovery_key: &Secret,
        new_password: &Secret,
    ) -> Result<(), LauncherError> {
        let resp = self
            .http
            .post(format!("{}/password/reset", self.base))
            .timeout(RESET_TIMEOUT)
            .json(&serde_json::json!({
                "email": email,
                "device_id": device_id,
                "recovery_key": recovery_key.expose(),
                "new_password": new_password.expose(),
            }))
            .send()
            .await
            .map_err(|e| LauncherError::from_reqwest(&e))?;
        if !resp.status().is_success() {
            return Err(error_from(resp).await);
        }
        Ok(())
    }
}
