use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dashmap::DashMap;
use sqlx::SqlitePool;

use crate::config::Config;
use crate::identity::IdentityCache;
use crate::netbird::NetbirdClient;
use crate::password::PasswordSetter;
use crate::presence::Presence;
use crate::recovery::Recovery;

pub struct Inner {
    pub config: Config,
    pub db: SqlitePool,
    pub netbird: Arc<NetbirdClient>,
    pub identity: IdentityCache,
    pub setter: Arc<dyn PasswordSetter>,
    pub recovery: Recovery,
    pub presence: Presence,
    pub approve_locks: DashMap<String, Arc<tokio::sync::Mutex<()>>>,
    pub vpn_ip_mismatch: Arc<AtomicBool>,
}

#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl Deref for AppState {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl AppState {
    pub fn new(
        config: Config,
        db: SqlitePool,
        setter: Arc<dyn PasswordSetter>,
        recovery: Recovery,
    ) -> anyhow::Result<Self> {
        let netbird = Arc::new(NetbirdClient::new(&config.netbird_api, config.pat_file.clone())?);
        Ok(Self(Arc::new(Inner {
            identity: IdentityCache::new(netbird.clone()),
            netbird,
            config,
            db,
            setter,
            recovery,
            presence: Presence::default(),
            approve_locks: DashMap::new(),
            vpn_ip_mismatch: Arc::new(AtomicBool::new(false)),
        })))
    }

    pub fn vpn_ip_ok(&self) -> bool {
        !self.vpn_ip_mismatch.load(Ordering::Relaxed)
    }
}
