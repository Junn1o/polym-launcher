use serde::Deserialize;

use crate::error::LauncherError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DaemonStatus {
    Idle,
    Connecting,
    Connected,
    NeedsLogin,
    LoginFailed,
    SessionExpired,
    #[default]
    Unknown,
}

impl DaemonStatus {
    fn from_wire(s: &str) -> Self {
        match s {
            "Idle" => Self::Idle,
            "Connecting" => Self::Connecting,
            "Connected" => Self::Connected,
            "NeedsLogin" => Self::NeedsLogin,
            "LoginFailed" => Self::LoginFailed,
            "SessionExpired" => Self::SessionExpired,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetbirdStatus {
    pub daemon_status: DaemonStatus,
    pub management_url: String,
    pub management_connected: bool,
    pub management_error: String,
    pub netbird_ip: String,
    pub fqdn: String,
    pub peers_connected: u32,
    pub peers_total: u32,
}

impl NetbirdStatus {
    pub fn ip_address(&self) -> &str {
        self.netbird_ip.split('/').next().unwrap_or_default()
    }

    pub fn short_name(&self) -> &str {
        self.fqdn.split('.').next().unwrap_or_default()
    }
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Wire {
    daemon_status: String,
    management: WireManagement,
    netbird_ip: String,
    fqdn: String,
    peers: WirePeers,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WireManagement {
    url: String,
    connected: bool,
    error: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WirePeers {
    total: u32,
    connected: u32,
}

pub fn parse_status(json: &str) -> Result<NetbirdStatus, LauncherError> {
    let w: Wire = serde_json::from_str(json).map_err(|e| {
        tracing::warn!(error = %e, "không đọc được netbird status --json");
        LauncherError::NetbirdCliFailed
    })?;
    Ok(NetbirdStatus {
        daemon_status: DaemonStatus::from_wire(&w.daemon_status),
        management_url: w.management.url,
        management_connected: w.management.connected,
        management_error: w.management.error,
        netbird_ip: w.netbird_ip,
        fqdn: w.fqdn,
        peers_connected: w.peers.connected,
        peers_total: w.peers.total,
    })
}
