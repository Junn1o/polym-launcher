pub mod download;
pub mod manifest;
pub mod verify;
pub mod worker;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use serde::Serialize;
use url::Url;

use crate::error::LauncherError;

pub use semver::Version;

pub use manifest::{
    Available, Decision, Manifest, ManifestError, Offer, Package, Target, build, decide, parse,
};
pub use verify::{SignatureError, UPDATE_PUBKEY, verify};
pub use worker::UpdateHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Ready,
    Installing,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AvailableView {
    pub version: String,
    pub notes: String,
    pub required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub received: u64,
    pub total: u64,
}

// data-model.md §UpdateView. `prompt` is false when only the periodic check found the version (toast, no dialog).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateView {
    pub current: String,
    pub phase: Phase,
    pub available: Option<AvailableView>,
    pub prompt: bool,
    pub progress: Option<Progress>,
    pub error: Option<LauncherError>,
    pub disk_needed: Option<u64>,
    pub fedora_url: Option<String>,
    pub just_updated: Option<String>,
    pub checked_at: Option<String>,
}

impl UpdateView {
    pub fn new(current: &Version, just_updated: Option<String>) -> Self {
        Self {
            current: current.to_string(),
            phase: Phase::Idle,
            available: None,
            prompt: false,
            progress: None,
            error: None,
            disk_needed: None,
            fedora_url: None,
            just_updated,
            checked_at: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchStart {
    // 206: the body continues from the requested offset.
    Partial,
    // 200: the server ignored the range, the body is the whole file.
    Full,
    // 416: the local file already has every byte.
    Complete,
}

#[async_trait]
pub trait Body: Send {
    async fn chunk(&mut self) -> Result<Option<Bytes>, LauncherError>;
}

#[async_trait]
pub trait UpdateSource: Send + Sync + 'static {
    async fn manifest(&self) -> Result<Vec<u8>, LauncherError>;
    async fn size(&self, url: &Url) -> Result<u64, LauncherError>;
    async fn fetch(&self, url: &Url, from: u64) -> Result<(FetchStart, Box<dyn Body>), LauncherError>;
}

pub trait UpdateOs: Send + Sync + 'static {
    fn free_space(&self, dir: &Path) -> std::io::Result<u64>;
}

#[async_trait]
pub trait Installer: Send + Sync + 'static {
    // On Windows a successful install exits the process, so Ok is only seen by fakes.
    async fn install(&self, version: &Version, package: &Path) -> Result<(), LauncherError>;
}

#[derive(Debug, Clone)]
pub struct UpdateConfig {
    pub dir: PathBuf,
    pub current: Version,
    pub target: Target,
    pub pubkey: String,
    pub period: Duration,
    pub retry: Duration,
    pub just_updated: Option<String>,
}

impl UpdateConfig {
    pub fn new(dir: PathBuf, current: Version) -> Self {
        Self {
            dir,
            current,
            target: Target::current(),
            pubkey: UPDATE_PUBKEY.to_string(),
            period: Duration::from_secs(6 * 3600),
            retry: Duration::from_secs(15 * 60),
            just_updated: None,
        }
    }
}

#[derive(Clone)]
pub struct UpdateDeps {
    pub source: Arc<dyn UpdateSource>,
    pub os: Arc<dyn UpdateOs>,
    pub installer: Arc<dyn Installer>,
}
