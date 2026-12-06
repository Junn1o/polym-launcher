use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

use crate::error::ApiError;
use crate::netbird::{NetbirdClient, Peer, User};

pub const TTL: Duration = Duration::from_secs(60);
pub const STALE_MAX: Duration = Duration::from_secs(300);

pub struct Snapshot {
    pub users: HashMap<String, User>,
    pub peers: Vec<Peer>,
}

impl Snapshot {
    pub fn peer_by_ip(&self, ip: IpAddr) -> Option<&Peer> {
        let ip = ip.to_string();
        self.peers.iter().find(|p| p.ip == ip)
    }

    pub fn user_by_email(&self, email: &str) -> Option<&User> {
        self.users.values().find(|u| !u.is_service_user && u.email.eq_ignore_ascii_case(email))
    }
}

#[derive(Clone)]
pub struct Caller {
    pub user: User,
    pub peer: Peer,
    pub ip: IpAddr,
}

struct Cached {
    snapshot: Arc<Snapshot>,
    fetched: Instant,
    fresh: bool,
}

pub struct IdentityCache {
    client: Arc<NetbirdClient>,
    inner: Mutex<Option<Cached>>,
}

impl IdentityCache {
    pub fn new(client: Arc<NetbirdClient>) -> Self {
        Self { client, inner: Mutex::new(None) }
    }

    pub async fn snapshot(&self) -> Result<Arc<Snapshot>, ApiError> {
        // The lock is held across the fetch so concurrent callers share one refresh.
        let mut guard = self.inner.lock().await;
        if let Some(c) = guard.as_ref() {
            if c.fresh && c.fetched.elapsed() < TTL {
                return Ok(c.snapshot.clone());
            }
        }
        match self.fetch().await {
            Ok(s) => {
                let s = Arc::new(s);
                *guard = Some(Cached { snapshot: s.clone(), fetched: Instant::now(), fresh: true });
                Ok(s)
            }
            Err(e) => match guard.as_ref() {
                Some(c) if c.fetched.elapsed() < STALE_MAX => {
                    tracing::warn!(error = %e, "dùng danh tính cũ vì NetBird lỗi");
                    Ok(c.snapshot.clone())
                }
                _ => Err(e.into()),
            },
        }
    }

    pub async fn invalidate(&self) {
        if let Some(c) = self.inner.lock().await.as_mut() {
            c.fresh = false;
        }
    }

    async fn fetch(&self) -> Result<Snapshot, crate::netbird::NetbirdError> {
        let (users, peers) = tokio::try_join!(self.client.list_users(), self.client.list_peers())?;
        Ok(Snapshot { users: users.into_iter().map(|u| (u.id.clone(), u)).collect(), peers })
    }

    pub async fn resolve(&self, ip: IpAddr) -> Result<Caller, ApiError> {
        let snap = self.snapshot().await?;
        let peer = snap.peer_by_ip(ip).ok_or_else(ApiError::unknown_peer)?;
        let user_id = peer.owner().ok_or_else(ApiError::unknown_peer)?;
        let user = snap.users.get(user_id).ok_or_else(ApiError::unknown_peer)?;
        Ok(Caller { user: user.clone(), peer: peer.clone(), ip })
    }
}
