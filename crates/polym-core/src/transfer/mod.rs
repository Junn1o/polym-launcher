use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::LauncherError;

pub mod client;
pub mod inbox;
pub mod names;
pub mod net;
pub mod server;
pub mod store;
pub mod worker;

pub const PORT: u16 = 47800;

pub type TransferId = String;
pub type OfferId = u64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerEntry {
    pub peer_id: String,
    pub peer_name: String,
    // The mailbox of this machine's owner; empty from a gateway older than 006.
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub user_name: String,
    #[serde(default)]
    pub email: String,
    pub ip: String,
    #[serde(default)]
    pub receiving: bool,
}

impl PeerEntry {
    pub fn display_name(&self) -> &str {
        display(&self.user_name, &self.email)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserEntry {
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DirectoryView {
    pub peers: Vec<PeerEntry>,
    pub others: Vec<UserEntry>,
    pub share_ready: bool,
}

// Name to show and to file under: the user's name, or the part of the email before `@`.
pub fn display<'a>(name: &'a str, email: &'a str) -> &'a str {
    if !name.trim().is_empty() { name.trim() } else { email.split('@').next().unwrap_or(email) }
}

// The private gateway: who is online, every user (for the mailbox), and this machine's "receiving" heartbeat.
#[async_trait]
pub trait Directory: Send + Sync {
    async fn peers(&self) -> Result<Vec<PeerEntry>, LauncherError>;
    async fn users(&self) -> Result<Vec<UserEntry>, LauncherError>;
    async fn presence(&self, receiving: bool) -> Result<(), LauncherError>;
}

pub trait ReceiveOs: Send + Sync + 'static {
    fn free_space(&self, dir: &Path) -> io::Result<u64>;
    fn hide(&self, dir: &Path) -> io::Result<()>;
}

pub trait ReceiveSettings: Send + Sync + 'static {
    fn receive_files(&self) -> bool;
    fn set_receive_files(&self, on: bool);
    // Resolved receive folder: the chosen one, or Downloads\Polym.
    fn receive_root(&self) -> PathBuf;
    fn set_receive_dir(&self, dir: Option<PathBuf>);
    fn invite_dismissed(&self) -> bool;
    fn dismiss_invite(&self);
}

pub trait Notify: Send + Sync + 'static {
    fn offer_arrived(&self, offer: &OfferView);
    // Number of offers still waiting for an answer; the window stays on top while it is above zero.
    fn offers_pending(&self, count: usize);
    fn received(&self, sender: &str, files: usize, dir: &Path);
    fn inbox(&self, inbox: &InboxView);
    fn receiving(&self, on: bool);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    Send,
    Receive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Via {
    Direct,
    Inbox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Preparing,
    WaitingAccept,
    Sending,
    Receiving,
    Reconnecting,
    Copying,
    Done,
    Declined,
    TimedOut,
    Cancelled,
    Interrupted,
    Failed,
}

impl State {
    pub fn is_final(self) -> bool {
        matches!(self, Self::Done | Self::Declined | Self::TimedOut | Self::Cancelled | Self::Failed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileState {
    Pending,
    Transferring,
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireFile {
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub size: u64,
    pub sha256: String,
    // Sender only: where the file is read from and how it looked when it was hashed.
    #[serde(default)]
    pub path: Option<PathBuf>,
    #[serde(default)]
    pub modified: Option<SystemTime>,
    pub state: FileState,
    #[serde(default)]
    pub done_bytes: u64,
    #[serde(default)]
    pub saved_as: Option<PathBuf>,
    #[serde(default)]
    pub error: Option<LauncherError>,
    // Sender: the file was in the offer, so the receiver knows it by its place among offered files.
    #[serde(default)]
    pub offered: bool,
}

impl FileEntry {
    pub fn new(name: &str, size: u64, sha256: &str) -> Self {
        Self {
            name: name.into(),
            size,
            sha256: sha256.into(),
            path: None,
            modified: None,
            state: FileState::Pending,
            done_bytes: 0,
            saved_as: None,
            error: None,
            offered: false,
        }
    }

    pub fn wire(&self) -> WireFile {
        WireFile { name: self.name.clone(), size: self.size, sha256: self.sha256.clone() }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerRef {
    #[serde(default)]
    pub peer_id: String,
    #[serde(default)]
    pub peer_name: String,
    #[serde(default)]
    pub user_name: String,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub ip: String,
}

impl From<&PeerEntry> for PeerRef {
    fn from(p: &PeerEntry) -> Self {
        Self {
            peer_id: p.peer_id.clone(),
            peer_name: p.peer_name.clone(),
            user_name: p.display_name().to_string(),
            user_id: p.user_id.clone(),
            ip: p.ip.clone(),
        }
    }
}

// data-model.md "Transfer": kept on disk at <state_dir>\<id>.json until it ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transfer {
    pub id: TransferId,
    pub direction: Direction,
    pub via: Via,
    pub peer: PeerRef,
    pub files: Vec<FileEntry>,
    // Receiver: the receive folder when the offer was accepted.
    #[serde(default)]
    pub root: Option<PathBuf>,
    pub state: State,
    #[serde(default)]
    pub error: Option<LauncherError>,
    // Unix seconds of the last activity; an interrupted transfer is dropped 24 hours after it.
    pub updated_at: u64,
    // Sender: the id the receiver gave this transfer when it accepted.
    #[serde(default)]
    pub remote_id: Option<String>,
}

impl Transfer {
    pub fn total(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    pub fn done(&self) -> u64 {
        self.files.iter().map(|f| if f.state == FileState::Done { f.size } else { f.done_bytes }).sum()
    }

    pub fn touch(&mut self) {
        self.updated_at = now_secs();
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileView {
    pub name: String,
    pub size: u64,
    pub done: u64,
    pub state: FileState,
    pub error: Option<LauncherError>,
    pub saved_as: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TransferView {
    pub id: TransferId,
    pub direction: Direction,
    pub via: Via,
    pub user_name: String,
    pub peer_name: String,
    pub state: State,
    pub error: Option<LauncherError>,
    pub files: Vec<FileView>,
    pub total: u64,
    pub done: u64,
    // Bytes per second over the last 5 seconds, and seconds left at that pace.
    pub rate: u64,
    pub eta: Option<u64>,
    pub folder: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfferFile {
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfferView {
    pub id: OfferId,
    pub user_name: String,
    pub peer_name: String,
    pub files: Vec<OfferFile>,
    pub total: u64,
    // Bytes still to come: less than `total` when this continues an interrupted transfer.
    pub remaining: u64,
    pub resume: bool,
    // Unix seconds when the offer is declined on its own.
    pub deadline: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct InboxSender {
    pub name: String,
    pub files: usize,
    pub bytes: u64,
    pub batches: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct InboxView {
    pub by_sender: Vec<InboxSender>,
    pub hidden: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TransfersView {
    pub supported: bool,
    pub receiving: bool,
    pub receive_dir: PathBuf,
    pub invite: bool,
    pub offers: Vec<OfferView>,
    pub active: Vec<TransferView>,
    pub inbox: InboxView,
}
