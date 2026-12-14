use polym_names::NameKind;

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
