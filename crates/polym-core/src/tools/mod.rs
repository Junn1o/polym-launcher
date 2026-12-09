pub mod launch;
pub mod runs;
pub mod view;
pub mod worker;

use std::io;
use std::path::Path;

use serde::Serialize;
use tokio::sync::mpsc;

pub use polym_toolcfg::{ToolConfig, ToolKind};

pub use launch::{LaunchSpec, Output};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Linux,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(windows) { Self::Windows } else { Self::Linux }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Linux => "linux",
        }
    }
}

pub fn kind_key(kind: ToolKind) -> &'static str {
    match kind {
        ToolKind::Python => "python",
        ToolKind::Exe => "exe",
        ToolKind::Bat => "bat",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolCard {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: Option<String>,
    pub kind: &'static str,
    pub console: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoryView {
    pub id: String,
    pub name: String,
    pub tools: Vec<ToolCard>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UiView {
    pub title: String,
    pub accent: String,
    pub announcement: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FeaturesView {
    pub send_file: bool,
    pub rename_desktop: bool,
    pub approve_pending: bool,
}

impl FeaturesView {
    pub const ALL_ON: Self = Self { send_file: true, rename_desktop: true, approve_pending: true };

    pub fn from_config(cfg: Option<&ToolConfig>) -> Self {
        let flag = |k: &str| cfg.and_then(|c| c.features.get(k).copied()).unwrap_or(true);
        Self {
            send_file: flag("send_file"),
            rename_desktop: flag("rename_desktop"),
            approve_pending: flag("approve_pending"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConfigError {
    pub lines: Vec<usize>,
    pub unsupported_schema: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolsView {
    pub supported: bool,
    pub drive_ready: bool,
    pub ui: UiView,
    pub features: FeaturesView,
    pub categories: Vec<CategoryView>,
    pub pinned: Vec<ToolCard>,
    pub config_error: Option<ConfigError>,
    pub running: Vec<String>,
}

impl ToolsView {
    // Fedora (spec FR-050) and the state before anything was read.
    pub fn unsupported() -> Self {
        Self { supported: false, ..Self::empty() }
    }

    pub fn empty() -> Self {
        Self {
            supported: true,
            drive_ready: false,
            ui: UiView {
                title: "Polym".into(),
                accent: polym_toolcfg::DEFAULT_ACCENT.into(),
                announcement: String::new(),
            },
            features: FeaturesView::ALL_ON,
            categories: Vec::new(),
            pinned: Vec::new(),
            config_error: None,
            running: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogStream {
    Out,
    Err,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LogLine {
    pub stream: LogStream,
    pub text: String,
}

// File access on the tool drive. Every call may block until the SMB timeout, so callers run it off the async
// threads with a timeout.
pub trait ToolFs: Send + Sync {
    fn read_config(&self, path: &Path) -> io::Result<String>;
    fn exists(&self, path: &Path) -> bool;
    fn read_icon(&self, path: &Path, max: u64) -> io::Result<Vec<u8>>;
}

pub trait ProcessOs: Send + Sync {
    // Errors are raw Win32 codes.
    fn spawn(&self, spec: &LaunchSpec) -> Result<Box<dyn Running>, u32>;
}

pub trait Running: Send {
    // Lines of a piped run; None for a run whose output goes elsewhere.
    fn take_output(&mut self) -> Option<mpsc::UnboundedReceiver<LogLine>>;
    // Blocks until the process exits.
    fn wait(&mut self) -> i32;
    fn stopper(&self) -> Box<dyn Fn() + Send + Sync>;
}

pub trait ToolCache: Send + Sync {
    fn load(&self) -> Option<String>;
    fn store(&self, text: &str) -> io::Result<()>;
}
