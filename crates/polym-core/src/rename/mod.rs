use async_trait::async_trait;
use polym_names::NameKind;
use serde::Serialize;

use crate::error::LauncherError;
use crate::private::Private;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameKind {
    Network,
    Host,
}

impl RenameKind {
    fn as_str(self) -> &'static str {
        match self {
            RenameKind::Network => "network",
            RenameKind::Host => "host",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Platform {
    Windows,
    Linux,
}

impl Platform {
    pub fn name_kind(self) -> NameKind {
        match self {
            Platform::Windows => NameKind::Windows,
            Platform::Linux => NameKind::Linux,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Blocked {
    NotConnected,
    DomainJoined,
}

// A failed OS rename, with the Windows error code for the admin bundle when there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostFailure {
    pub error: LauncherError,
    pub win32: Option<u32>,
}

impl From<LauncherError> for HostFailure {
    fn from(error: LauncherError) -> Self {
        Self { error, win32: None }
    }
}

// The machine's own name: Windows through polym-helper (one UAC), Fedora through pkexec.
#[async_trait]
pub trait HostOs: Send + Sync {
    fn platform(&self) -> Platform;
    fn current(&self) -> Result<String, LauncherError>;
    // Windows: the name waiting for a restart. Fedora: always None.
    fn pending(&self) -> Option<String>;
    fn domain_joined(&self) -> bool;
    async fn rename(&self, name: &str) -> Result<(), HostFailure>;
    async fn restart(&self) -> Result<(), LauncherError>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NetworkView {
    pub current: Option<String>,
    pub blocked: Option<Blocked>,
    pub unsynced: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HostView {
    pub platform: Platform,
    pub current: String,
    pub pending: Option<String>,
    pub blocked: Option<Blocked>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RenameView {
    pub network: NetworkView,
    pub host: HostView,
}

pub fn network_view(connected: bool, peer_name: Option<&str>, unsynced: Option<&str>) -> NetworkView {
    NetworkView {
        current: peer_name.filter(|n| !n.is_empty()).map(str::to_string),
        blocked: (!connected).then_some(Blocked::NotConnected),
        unsynced: unsynced.map(str::to_string),
    }
}

pub fn host_view(os: &dyn HostOs) -> HostView {
    HostView {
        platform: os.platform(),
        current: os.current().unwrap_or_default(),
        pending: os.pending(),
        blocked: os.domain_joined().then_some(Blocked::DomainJoined),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value")]
pub enum NetworkSync {
    Synced(String),
    Skipped,
    Failed(LauncherError),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HostRenameOutcome {
    pub name: String,
    pub needs_restart: bool,
    pub network: NetworkSync,
}

// FR-032: one line per attempt. Machine names are not secrets.
pub fn log_attempt(
    kind: RenameKind,
    old: &str,
    new: &str,
    result: Result<(), LauncherError>,
    win32: Option<u32>,
) {
    let result = result.err().map_or("ok", |e| e.code());
    let win32 = win32.map_or_else(|| "-".to_string(), |c| c.to_string());
    tracing::info!("rename kind={} old={old} new={new} result={result} win32={win32}", kind.as_str());
}

// The UI never sends a name that breaks the rules; checking again keeps a stale screen from reaching the gateway.
pub async fn rename_network(
    p: &dyn Private,
    current: Option<&str>,
    name: &str,
) -> Result<String, LauncherError> {
    let old = current.unwrap_or("");
    let result = if polym_names::check(NameKind::Network, name, current).ok {
        p.rename_peer(name).await
    } else {
        Err(LauncherError::RenameFailed)
    };
    log_attempt(RenameKind::Network, old, name, result.as_ref().map(|_| ()).map_err(|e| *e), None);
    result
}

// Research R8: the OS rename comes first; the network name follows only when it worked and the VPN is up.
pub async fn rename_host(
    os: &dyn HostOs,
    p: &dyn Private,
    connected: bool,
    name: &str,
) -> Result<HostRenameOutcome, HostFailure> {
    let old = os.current().unwrap_or_default();
    let result = if os.domain_joined() {
        Err(LauncherError::RenameDomainJoined.into())
    } else if !polym_names::check(os.platform().name_kind(), name, Some(&old)).ok {
        Err(LauncherError::RenameFailed.into())
    } else {
        os.rename(name).await
    };
    let win32 = result.err().and_then(|f| f.win32);
    log_attempt(RenameKind::Host, &old, name, result.map_err(|f| f.error), win32);
    result?;
    let network = if connected {
        match rename_network(p, None, &polym_names::sync_name(name)).await {
            Ok(n) => NetworkSync::Synced(n),
            Err(e) => NetworkSync::Failed(e),
        }
    } else {
        NetworkSync::Skipped
    };
    Ok(HostRenameOutcome {
        name: name.to_string(),
        needs_restart: os.platform() == Platform::Windows,
        network,
    })
}
