use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::{Direction, State, Transfer, Via};
use crate::error::LauncherError;

// One JSON file per unfinished transfer (research R7), so "Gửi tiếp" survives the launcher closing.
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    pub fn save(&self, t: &Transfer) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        write_atomic(&self.path(&t.id), &serde_json::to_vec(t).map_err(io::Error::other)?)
    }

    pub fn remove(&self, id: &str) {
        let _ = std::fs::remove_file(self.path(id));
    }

    // Unreadable files are skipped: a broken record must not stop the launcher.
    pub fn load_all(&self) -> Vec<Transfer> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.extension().is_some_and(|x| x == "json")
                    && p.file_name().is_some_and(|n| n != "history.json")
            })
            .filter_map(|p| std::fs::read(&p).ok())
            .filter_map(|b| serde_json::from_slice::<Transfer>(&b).ok())
            .collect()
    }
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

const HISTORY_MAX: usize = 500;
const HISTORY_DAYS: u64 = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HistoryStatus {
    Done,
    Declined,
    TimedOut,
    Interrupted,
    Failed,
    Cancelled,
    Inbox,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryFile {
    pub name: String,
    pub size: u64,
    #[serde(default)]
    pub saved_as: Option<PathBuf>,
}

// data-model.md "Lịch sử".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub direction: Direction,
    pub via: Via,
    pub peer_name: String,
    pub files: Vec<HistoryFile>,
    pub total: u64,
    // Unix seconds.
    pub at: u64,
    pub status: HistoryStatus,
    #[serde(default)]
    pub error: Option<LauncherError>,
    #[serde(default)]
    pub folder: Option<PathBuf>,
}

impl HistoryEntry {
    // None for states that are not an ending.
    pub fn of(t: &Transfer) -> Option<Self> {
        let status = match t.state {
            State::Done if t.via == Via::Inbox && t.direction == Direction::Send => HistoryStatus::Inbox,
            State::Done => HistoryStatus::Done,
            State::Declined => HistoryStatus::Declined,
            State::TimedOut => HistoryStatus::TimedOut,
            State::Cancelled => HistoryStatus::Cancelled,
            State::Failed => HistoryStatus::Failed,
            State::Interrupted => HistoryStatus::Interrupted,
            _ => return None,
        };
        let folder =
            t.files.iter().find_map(|f| f.saved_as.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf));
        Some(Self {
            id: t.id.clone(),
            direction: t.direction,
            via: t.via,
            peer_name: super::display(&t.peer.user_name, &t.peer.peer_name).to_string(),
            files: t
                .files
                .iter()
                .map(|f| HistoryFile { name: f.name.clone(), size: f.size, saved_as: f.saved_as.clone() })
                .collect(),
            total: t.total(),
            at: t.updated_at,
            status,
            error: t.error,
            folder: if t.direction == Direction::Receive { folder } else { None },
        })
    }
}

pub struct History {
    path: PathBuf,
    entries: Mutex<Vec<HistoryEntry>>,
}

impl History {
    pub fn load(path: PathBuf) -> Self {
        let entries =
            std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { path, entries: Mutex::new(entries) }
    }

    // Adds or replaces the entry for this transfer, newest first, within 500 entries and 90 days.
    pub fn push(&self, e: HistoryEntry, now: u64) {
        let mut entries = self.entries.lock().unwrap();
        entries.retain(|x| x.id != e.id);
        entries.insert(0, e);
        entries.sort_by_key(|a| std::cmp::Reverse(a.at));
        entries.retain(|x| now.saturating_sub(x.at) <= HISTORY_DAYS * 86_400);
        entries.truncate(HISTORY_MAX);
        let bytes = serde_json::to_vec(&*entries).unwrap_or_default();
        drop(entries);
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = write_atomic(&self.path, &bytes) {
            tracing::warn!(error = %e, "không ghi được lịch sử gửi file");
        }
    }

    pub fn list(&self) -> Vec<HistoryEntry> {
        self.entries.lock().unwrap().clone()
    }
}
