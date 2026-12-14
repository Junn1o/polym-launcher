use std::net::Ipv4Addr;
use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;

use crate::error::LauncherError;
use crate::onboard::{Idp, error_from};
use crate::recovery::AccountInfo;
use crate::secret::Secret;
use crate::transfer::{Directory, PeerEntry, UserEntry};
use crate::update::{Body, FetchStart, UpdateSource};

const TIMEOUT: Duration = Duration::from_secs(10);
pub const RESET_TIMEOUT: Duration = Duration::from_secs(20);
// Downloads have no overall deadline; a stalled body fails after READ_TIMEOUT.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

// The gateway reachable only inside the VPN; it knows the caller from the peer IP.
#[async_trait]
pub trait Private: Send + Sync {
    async fn me(&self) -> Result<AccountInfo, LauncherError>;
    async fn enroll(&self, device_id: &str) -> Result<Secret, LauncherError>;
    async fn password_reset(&self, new_password: &Secret) -> Result<(), LauncherError>;
    async fn smb_credential(&self) -> Result<SmbCredential, LauncherError>;
    // PUT /peer-name: renames this machine in the network and returns the name the gateway kept.
    async fn rename_peer(&self, name: &str) -> Result<String, LauncherError>;
}

// The shared Samba account (design D10). Shares are mapped by `ip`; `host` is only shown.
#[derive(Debug, Deserialize)]
pub struct SmbCredential {
    pub host: String,
    pub ip: Ipv4Addr,
    pub user: String,
    pub password: Secret,
}

pub struct PrivateClient {
    http: reqwest::Client,
    download: reqwest::Client,
    base: String,
}

#[derive(Deserialize)]
struct WireMe {
    #[serde(default)]
    user_id: String,
    email: String,
    #[serde(default)]
    name: String,
    role: String,
    idp: String,
    #[serde(default)]
    peer_name: String,
}

#[derive(Deserialize)]
struct WireRename {
    name: String,
}

#[derive(Deserialize)]
struct WireEnroll {
    recovery_key: Secret,
}

impl PrivateClient {
    pub fn new(base: &str) -> Self {
        let http = reqwest::Client::builder().timeout(TIMEOUT).build().expect("reqwest client");
        let download = reqwest::Client::builder()
            .connect_timeout(TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .expect("reqwest client");
        Self { http, download, base: base.trim_end_matches('/').to_string() }
    }

    async fn send(&self, req: reqwest::RequestBuilder) -> Result<reqwest::Response, LauncherError> {
        let resp = req.send().await.map_err(|e| {
            let err = LauncherError::from_reqwest(&e);
            tracing::warn!(error = %e.without_url(), "không gọi được gateway private");
            err
        })?;
        if resp.status().is_success() { Ok(resp) } else { Err(error_from(resp).await) }
    }
}

#[async_trait]
impl Private for PrivateClient {
    async fn me(&self) -> Result<AccountInfo, LauncherError> {
        let resp = self.send(self.http.get(format!("{}/me", self.base))).await?;
        let w: WireMe = resp.json().await.map_err(|_| LauncherError::ServerError)?;
        Ok(AccountInfo::new(&w.email, &w.name, Idp::from_wire(&w.idp), &w.role)
            .with_user_id(&w.user_id)
            .with_peer_name(&w.peer_name))
    }

    async fn enroll(&self, device_id: &str) -> Result<Secret, LauncherError> {
        let req = self
            .http
            .post(format!("{}/recovery/enroll", self.base))
            .json(&serde_json::json!({ "device_id": device_id }));
        let w: WireEnroll = self.send(req).await?.json().await.map_err(|_| LauncherError::ServerError)?;
        Ok(w.recovery_key)
    }

    async fn password_reset(&self, new_password: &Secret) -> Result<(), LauncherError> {
        let req = self
            .http
            .post(format!("{}/password/reset", self.base))
            .timeout(RESET_TIMEOUT)
            .json(&serde_json::json!({ "new_password": new_password.expose() }));
        self.send(req).await.map(|_| ())
    }

    async fn smb_credential(&self) -> Result<SmbCredential, LauncherError> {
        let resp = self.send(self.http.get(format!("{}/smb-credential", self.base))).await?;
        resp.json().await.map_err(|_| LauncherError::ServerError)
    }

    async fn rename_peer(&self, name: &str) -> Result<String, LauncherError> {
        let req =
            self.http.put(format!("{}/peer-name", self.base)).json(&serde_json::json!({ "name": name }));
        // A rejected name (400) or a gateway fault reads better as "could not rename" on the rename screen.
        let resp = self.send(req).await.map_err(|e| match e {
            LauncherError::ServerError => LauncherError::RenameFailed,
            e => e,
        })?;
        let w: WireRename = resp.json().await.map_err(|_| LauncherError::RenameFailed)?;
        Ok(w.name)
    }
}

#[async_trait]
impl Directory for PrivateClient {
    async fn peers(&self) -> Result<Vec<PeerEntry>, LauncherError> {
        let resp = self.send(self.http.get(format!("{}/peers", self.base))).await?;
        resp.json().await.map_err(|_| LauncherError::ServerError)
    }

    async fn users(&self) -> Result<Vec<UserEntry>, LauncherError> {
        let resp = self.send(self.http.get(format!("{}/users", self.base))).await?;
        resp.json().await.map_err(|_| LauncherError::ServerError)
    }

    async fn presence(&self, receiving: bool) -> Result<(), LauncherError> {
        let req = self
            .http
            .post(format!("{}/presence", self.base))
            .json(&serde_json::json!({ "receiving": receiving }));
        self.send(req).await.map(|_| ())
    }
}

#[async_trait]
impl Body for reqwest::Response {
    async fn chunk(&mut self) -> Result<Option<bytes::Bytes>, LauncherError> {
        reqwest::Response::chunk(self).await.map_err(|e| {
            let err = LauncherError::from_reqwest(&e);
            tracing::warn!(error = %e.without_url(), "tải gói cập nhật bị ngắt");
            err
        })
    }
}

// specs/008-launcher-self-update research R5: the gateway serves /release/{file} with Range support.
#[async_trait]
impl UpdateSource for PrivateClient {
    async fn manifest(&self) -> Result<Vec<u8>, LauncherError> {
        let resp = self.send(self.http.get(format!("{}/release", self.base))).await?;
        let bytes = resp.bytes().await.map_err(|e| LauncherError::from_reqwest(&e.without_url()))?;
        Ok(bytes.to_vec())
    }

    async fn size(&self, url: &url::Url) -> Result<u64, LauncherError> {
        let resp = self.send(self.http.head(url.clone())).await?;
        resp.headers()
            .get(reqwest::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .ok_or(LauncherError::ServerError)
    }

    async fn fetch(&self, url: &url::Url, from: u64) -> Result<(FetchStart, Box<dyn Body>), LauncherError> {
        let req = self.download.get(url.clone()).header(reqwest::header::RANGE, format!("bytes={from}-"));
        let resp = req.send().await.map_err(|e| {
            let err = LauncherError::from_reqwest(&e);
            tracing::warn!(error = %e.without_url(), "không tải được gói cập nhật");
            err
        })?;
        let start = match resp.status().as_u16() {
            206 => FetchStart::Partial,
            416 => FetchStart::Complete,
            s if (200..300).contains(&s) => FetchStart::Full,
            _ => return Err(error_from(resp).await),
        };
        Ok((start, Box::new(resp)))
    }
}
