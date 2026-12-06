pub mod classify;
pub mod process;
pub mod status;

use std::path::PathBuf;

use async_trait::async_trait;
use tokio::sync::{mpsc, oneshot};

use crate::error::LauncherError;
pub use status::{DaemonStatus, NetbirdStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpExit {
    Running,
    Ok,
    Failed(Option<i32>),
    Killed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpOutcome {
    pub login_url: Option<String>,
    pub exit: UpExit,
    pub output_tail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpEvent {
    LoginUrl(String),
    Exited(UpOutcome),
}

// A running `netbird up`. Dropping `kill` (or sending on it) stops the process; the last event is always
// `Exited`.
pub struct UpRun {
    pub events: mpsc::Receiver<UpEvent>,
    pub kill: oneshot::Sender<()>,
}

#[async_trait]
pub trait NetbirdCli: Send + Sync {
    fn locate(&self) -> Option<PathBuf>;
    async fn status(&self) -> Result<NetbirdStatus, LauncherError>;
    async fn up(&self, management_url: &str) -> Result<UpRun, LauncherError>;
    async fn down(&self) -> Result<(), LauncherError>;
    async fn version(&self) -> Option<String>;
}
