use crate::error::LauncherError;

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
pub fn log_attempt(kind: RenameKind, old: &str, new: &str, result: Result<(), LauncherError>, win32: Option<u32>) {
    let result = result.err().map_or("ok", |e| e.code());
    let win32 = win32.map_or_else(|| "-".to_string(), |c| c.to_string());
    tracing::info!("rename kind={} old={old} new={new} result={result} win32={win32}", kind.as_str());
}