use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use polym_core::drives::{DriveConfig, DriveKind, Letters};
use polym_core::recovery::{AccountInfo, is_valid_device_id, new_device_id};
use polym_core::transfer::ReceiveSettings;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    run_in_background: bool,
    device_id: String,
    last_account: Option<AccountInfo>,
    drives: StoredDrives,
    receive_files: bool,
    receive_dir: Option<PathBuf>,
    receive_invite_dismissed: bool,
    updated_from: Option<String>,
    #[serde(deserialize_with = "lenient")]
    appearance: Appearance,
    // None until the user pins or unpins once; until then the admin's home_pinned list applies.
    pinned_tools: Option<Vec<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Glass,
    Flat,
    Classic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    #[default]
    System,
    On,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

// Per-machine look (specs/011 data-model.md). The scene name is checked on the web side, where the scene list lives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appearance {
    pub mode: Mode,
    pub blur: u8,
    pub wallpaper: String,
    #[serde(default)]
    pub motion: Motion,
    #[serde(default)]
    pub theme: Theme,
}

pub const MAX_BLUR: u8 = 40;
const DEFAULT_WALLPAPER: &str = "nui";

impl Default for Appearance {
    fn default() -> Self {
        Self {
            mode: Mode::Classic,
            blur: 0,
            wallpaper: DEFAULT_WALLPAPER.into(),
            motion: Motion::Off,
            theme: Theme::System,
        }
    }
}

impl Appearance {
    pub fn sanitized(mut self) -> Self {
        self.blur = self.blur.min(MAX_BLUR);
        if self.wallpaper.trim().is_empty() {
            self.wallpaper = DEFAULT_WALLPAPER.into();
        }
        self
    }
}

// A broken appearance value must not throw away the rest of the file (device id, drives).
fn lenient<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Appearance, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value::<Appearance>(v).map(Appearance::sanitized).unwrap_or_default())
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct StoredDrives {
    letters: Letters,
    server_ip: Option<Ipv4Addr>,
}

impl Default for Stored {
    fn default() -> Self {
        Self {
            run_in_background: true,
            device_id: String::new(),
            last_account: None,
            drives: StoredDrives::default(),
            receive_files: false,
            receive_dir: None,
            receive_invite_dismissed: false,
            updated_from: None,
            appearance: Appearance::default(),
            pinned_tools: None,
        }
    }
}

// Per-user switches kept next to the logs. A missing or broken file means the defaults.
// The folder is not the Tauri app-data folder, so uninstalling keeps it and the device id survives a reinstall.
pub struct Settings {
    path: PathBuf,
    stored: Mutex<Stored>,
    downloads: PathBuf,
}

impl Settings {
    pub fn load(path: PathBuf) -> Self {
        let mut stored: Stored = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        stored.drives.letters = stored.drives.letters.sanitized();
        if !is_valid_device_id(&stored.device_id) {
            stored.device_id = new_device_id();
            if let Err(e) = write(&path, &stored) {
                tracing::warn!(error = %e, "không ghi được mã máy");
            }
        }
        Self { path, stored: Mutex::new(stored), downloads: PathBuf::new() }
    }

    // The user's Downloads folder, under which received files go unless another folder was chosen.
    pub fn with_downloads(mut self, dir: PathBuf) -> Self {
        self.downloads = dir;
        self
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

    pub fn pinned_tools(&self) -> Option<Vec<String>> {
        self.stored.lock().unwrap().pinned_tools.clone()
    }

    pub fn set_pinned_tools(&self, ids: Option<Vec<String>>) -> std::io::Result<()> {
        self.update(|s| s.pinned_tools = ids)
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

    pub fn appearance(&self) -> Appearance {
        self.stored.lock().unwrap().appearance.clone()
    }

    pub fn set_appearance(&self, appearance: Appearance) -> std::io::Result<()> {
        self.update(|s| s.appearance = appearance.sanitized())
    }

    // Written right before the installer runs (specs/008 research R7).
    pub fn set_updated_from(&self, version: &str) -> std::io::Result<()> {
        self.update(|s| s.updated_from = Some(version.to_string()))
    }

    // At start: the new version when the last install moved us forward, once; the key is always cleared.
    pub fn take_updated_from(&self, current: &str) -> Option<String> {
        let from = self.stored.lock().unwrap().updated_from.clone()?;
        if let Err(e) = self.update(|s| s.updated_from = None) {
            tracing::warn!(error = %e, "không xoá được dấu cập nhật");
        }
        if from == current {
            tracing::warn!(version = current, "lần cài bản cập nhật trước không đổi phiên bản");
            return None;
        }
        tracing::info!(from = %from, to = current, "đã cập nhật launcher");
        Some(current.to_string())
    }
}

impl DriveConfig for Settings {
    fn letters(&self) -> Letters {
        self.stored.lock().unwrap().drives.letters
    }

    fn set_letter(&self, kind: DriveKind, letter: char) {
        if let Err(e) = self.update(|s| s.drives.letters.set(kind, letter)) {
            tracing::warn!(error = %e, "không ghi được ký tự ổ");
        }
    }

    fn server_ip(&self) -> Option<Ipv4Addr> {
        self.stored.lock().unwrap().drives.server_ip
    }

    fn set_server_ip(&self, ip: Ipv4Addr) {
        if self.server_ip() == Some(ip) {
            return;
        }
        if let Err(e) = self.update(|s| s.drives.server_ip = Some(ip)) {
            tracing::warn!(error = %e, "không ghi được địa chỉ máy chủ ổ mạng");
        }
    }
}

impl ReceiveSettings for Settings {
    fn receive_files(&self) -> bool {
        self.stored.lock().unwrap().receive_files
    }

    fn set_receive_files(&self, on: bool) {
        if let Err(e) = self.update(|s| s.receive_files = on) {
            tracing::warn!(error = %e, "không ghi được cài đặt nhận file");
        }
    }

    fn receive_root(&self) -> PathBuf {
        self.stored.lock().unwrap().receive_dir.clone().unwrap_or_else(|| self.downloads.join("Polym"))
    }

    fn set_receive_dir(&self, dir: Option<PathBuf>) {
        if let Err(e) = self.update(|s| s.receive_dir = dir) {
            tracing::warn!(error = %e, "không ghi được thư mục nhận file");
        }
    }

    fn invite_dismissed(&self) -> bool {
        self.stored.lock().unwrap().receive_invite_dismissed
    }

    fn dismiss_invite(&self) {
        if let Err(e) = self.update(|s| s.receive_invite_dismissed = true) {
            tracing::warn!(error = %e, "không ghi được cài đặt nhận file");
        }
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
        assert_eq!(
            fields,
            [
                "appearance",
                "device_id",
                "drives",
                "last_account",
                "pinned_tools",
                "receive_dir",
                "receive_files",
                "receive_invite_dismissed",
                "run_in_background",
                "updated_from"
            ]
        );
        assert!(!raw.to_string().contains("key"), "{raw}");

        std::fs::write(&path, "not json").unwrap();
        let broken = Settings::load(path.clone());
        assert!(broken.run_in_background());
        assert!(is_valid_device_id(&broken.device_id()));
        assert_eq!(broken.last_account(), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drives_default_round_trip_and_survive_old_or_broken_files() {
        let dir = std::env::temp_dir().join(format!("polym-settings-drives-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        std::fs::write(&path, r#"{"run_in_background":false,"device_id":"x"}"#).unwrap();
        let old = Settings::load(path.clone());
        assert!(!old.run_in_background(), "file cũ không có khoá drives vẫn đọc được");
        assert_eq!(old.letters(), Letters::default());
        assert_eq!(old.server_ip(), None);

        old.set_letter(DriveKind::Tool, 'Y');
        old.set_server_ip(Ipv4Addr::new(100, 89, 253, 110));
        let again = Settings::load(path.clone());
        assert_eq!(again.letters().tool, 'Y');
        assert_eq!(again.server_ip(), Some(Ipv4Addr::new(100, 89, 253, 110)));
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("password"), "{raw}");

        std::fs::write(
            &path,
            r#"{"drives":{"letters":{"share":"1","release":"R","tool":"R"},"server_ip":"bad"}}"#,
        )
        .unwrap();
        let broken = Settings::load(path.clone());
        assert_eq!(broken.letters(), Letters::default());

        std::fs::write(&path, r#"{"drives":{"letters":{"share":"a","release":"R","tool":"T"}}}"#).unwrap();
        assert_eq!(Settings::load(path.clone()).letters(), Letters::default());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn receive_settings_default_off_and_round_trip() {
        let dir = std::env::temp_dir().join(format!("polym-settings-receive-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"run_in_background":true}"#).unwrap();

        let downloads = PathBuf::from(r"C:\Users\an\Downloads");
        let old = Settings::load(path.clone()).with_downloads(downloads.clone());
        assert!(!old.receive_files(), "nhận file mặc định tắt");
        assert!(!old.invite_dismissed());
        assert_eq!(old.receive_root(), downloads.join("Polym"));

        old.set_receive_files(true);
        old.set_receive_dir(Some(PathBuf::from(r"D:\Nhan")));
        old.dismiss_invite();
        let again = Settings::load(path.clone()).with_downloads(downloads.clone());
        assert!(again.receive_files());
        assert!(again.invite_dismissed());
        assert_eq!(again.receive_root(), PathBuf::from(r"D:\Nhan"));

        again.set_receive_dir(None);
        assert_eq!(again.receive_root(), downloads.join("Polym"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn updated_from_shows_once() {
        let dir = std::env::temp_dir().join(format!("polym-settings-update-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let s = Settings::load(path.clone());
        assert_eq!(s.take_updated_from("0.2.0"), None);
        s.set_updated_from("0.2.0").unwrap();
        let again = Settings::load(path.clone());
        assert_eq!(again.take_updated_from("0.2.1"), Some("0.2.1".into()));
        assert_eq!(Settings::load(path.clone()).take_updated_from("0.2.1"), None);

        again.set_updated_from("0.2.1").unwrap();
        assert_eq!(
            Settings::load(path.clone()).take_updated_from("0.2.1"),
            None,
            "install did not change the version"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pinned_tools_start_unset_and_round_trip() {
        let dir = std::env::temp_dir().join(format!("polym-settings-pins-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        std::fs::write(&path, r#"{"device_id":"x"}"#).unwrap();
        let s = Settings::load(path.clone());
        assert_eq!(s.pinned_tools(), None, "chưa ghim lần nào thì theo danh sách admin");
        s.set_pinned_tools(Some(vec!["b".into(), "a".into()])).unwrap();
        assert_eq!(Settings::load(path.clone()).pinned_tools(), Some(vec!["b".into(), "a".into()]));
        s.set_pinned_tools(Some(vec![])).unwrap();
        assert_eq!(Settings::load(path).pinned_tools(), Some(vec![]), "bỏ hết ghim khác với chưa ghim");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn appearance_defaults_cleans_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("polym-settings-look-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        std::fs::write(&path, r#"{"run_in_background":false,"device_id":"x"}"#).unwrap();
        let old = Settings::load(path.clone());
        assert_eq!(old.appearance(), Appearance::default(), "file cũ không có appearance");
        assert_eq!(old.appearance().mode, Mode::Classic);
        assert_eq!(old.appearance().wallpaper, "nui");

        old.set_appearance(Appearance {
            mode: Mode::Flat,
            blur: 12,
            wallpaper: "transparent".into(),
            motion: Motion::On,
            theme: Theme::Dark,
        })
        .unwrap();
        let again = Settings::load(path.clone());
        assert_eq!(
            again.appearance(),
            Appearance {
                mode: Mode::Flat,
                blur: 12,
                wallpaper: "transparent".into(),
                motion: Motion::On,
                theme: Theme::Dark
            }
        );
        assert!(!again.run_in_background());

        std::fs::write(&path, r#"{"device_id":"x","appearance":{"mode":"flat","blur":200,"wallpaper":" "}}"#)
            .unwrap();
        assert_eq!(
            Settings::load(path.clone()).appearance(),
            Appearance {
                mode: Mode::Flat,
                blur: MAX_BLUR,
                wallpaper: "nui".into(),
                motion: Motion::System,
                theme: Theme::System
            }
        );

        std::fs::write(&path, r#"{"run_in_background":false,"appearance":{"mode":"neon","blur":-3}}"#)
            .unwrap();
        let bad = Settings::load(path.clone());
        assert_eq!(bad.appearance(), Appearance::default());
        assert!(!bad.run_in_background(), "appearance hỏng không làm mất cài đặt khác");

        let classic = Appearance { mode: Mode::Classic, ..Appearance::default() };
        bad.set_appearance(classic.clone()).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains(r#""mode":"classic""#));
        assert_eq!(Settings::load(path.clone()).appearance(), classic);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
