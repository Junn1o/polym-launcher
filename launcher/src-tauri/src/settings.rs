use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    run_in_background: bool,
}

impl Default for Stored {
    fn default() -> Self {
        Self { run_in_background: true }
    }
}

// Per-user switches kept next to the logs. A missing or broken file means the defaults.
pub struct Settings {
    path: PathBuf,
    run_in_background: AtomicBool,
}

impl Settings {
    pub fn load(path: PathBuf) -> Self {
        let stored: Stored = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self { path, run_in_background: AtomicBool::new(stored.run_in_background) }
    }

    pub fn run_in_background(&self) -> bool {
        self.run_in_background.load(Ordering::Relaxed)
    }

    pub fn set_run_in_background(&self, on: bool) -> std::io::Result<()> {
        self.run_in_background.store(on, Ordering::Relaxed);
        write(&self.path, &Stored { run_in_background: on })
    }
}

fn write(path: &Path, stored: &Stored) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_vec(stored).map_err(std::io::Error::other)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_on_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("polym-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);

        assert!(Settings::load(path.clone()).run_in_background());

        Settings::load(path.clone()).set_run_in_background(false).unwrap();
        assert!(!Settings::load(path.clone()).run_in_background());

        std::fs::write(&path, "not json").unwrap();
        assert!(Settings::load(path.clone()).run_in_background());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
