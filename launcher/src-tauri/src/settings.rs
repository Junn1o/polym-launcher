use std::path::{Path, PathBuf};
use std::sync::Mutex;

use polym_core::recovery::{AccountInfo, is_valid_device_id, new_device_id};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    run_in_background: bool,
    device_id: String,
    last_account: Option<AccountInfo>,
}

impl Default for Stored {
    fn default() -> Self {
        Self { run_in_background: true, device_id: String::new(), last_account: None }
    }
}

// Per-user switches kept next to the logs. A missing or broken file means the defaults.
// The folder is not the Tauri app-data folder, so uninstalling keeps it and the device id survives a reinstall.
pub struct Settings {
    path: PathBuf,
    stored: Mutex<Stored>,
}

impl Settings {
    pub fn load(path: PathBuf) -> Self {
        let mut stored: Stored = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if !is_valid_device_id(&stored.device_id) {
            stored.device_id = new_device_id();
            if let Err(e) = write(&path, &stored) {
                tracing::warn!(error = %e, "không ghi được mã máy");
            }
        }
        Self { path, stored: Mutex::new(stored) }
    }

    fn update(&self, f: impl FnOnce(&mut Stored)) -> std::io::Result<()> {
        let mut s = self.stored.lock().unwrap();
        f(&mut s);
        write(&self.path, &s)
    }

    pub fn run_in_background(&self) -> bool {
        self.stored.lock().unwrap().run_in_background
    }

    pub fn set_run_in_background(&self, on: bool) -> std::io::Result<()> {
        self.update(|s| s.run_in_background = on)
    }

    pub fn device_id(&self) -> String {
        self.stored.lock().unwrap().device_id.clone()
    }

    pub fn last_account(&self) -> Option<AccountInfo> {
        self.stored.lock().unwrap().last_account.clone()
    }

    pub fn set_last_account(&self, account: &AccountInfo) -> std::io::Result<()> {
        self.update(|s| s.last_account = Some(account.clone()))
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
    use polym_core::onboard::Idp;

    use super::*;

    #[test]
    fn defaults_on_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("polym-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);

        let first = Settings::load(path.clone());
        assert!(first.run_in_background());
        let id = first.device_id();
        assert!(is_valid_device_id(&id));

        first.set_run_in_background(false).unwrap();
        let account = AccountInfo::new("an@cty.vn", "An", Idp::Local, "user");
        first.set_last_account(&account).unwrap();

        let again = Settings::load(path.clone());
        assert!(!again.run_in_background());
        assert_eq!(again.device_id(), id, "mã máy phải giữ nguyên qua các lần mở");
        assert_eq!(again.last_account(), Some(account));
        // The recovery key lives only in the OS secret store, never in this plain file.
        let raw: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let mut fields: Vec<_> = raw.as_object().unwrap().keys().cloned().collect();
        fields.sort();
        assert_eq!(fields, ["device_id", "last_account", "run_in_background"]);
        assert!(!raw.to_string().contains("key"), "{raw}");

        std::fs::write(&path, "not json").unwrap();
        let broken = Settings::load(path.clone());
        assert!(broken.run_in_background());
        assert!(is_valid_device_id(&broken.device_id()));
        assert_eq!(broken.last_account(), None);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
