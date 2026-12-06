use std::ffi::OsString;
use std::path::PathBuf;

pub const LAUNCHER_TOML_ENV: &str = "POLYM_LAUNCHER_TOML";

pub trait FeatureSource: Send + Sync {
    fn approve_pending(&self) -> bool;
}

pub struct DefaultFeatures;

impl FeatureSource for DefaultFeatures {
    fn approve_pending(&self) -> bool {
        true
    }
}

// Reads `[features]` from a file in the launcher.toml format. Feature 005 points it at the tool drive; until
// then the path only comes from POLYM_LAUNCHER_TOML. Anything missing or broken keeps the menu on.
pub struct FileFeatureSource {
    approve_pending: bool,
}

impl FileFeatureSource {
    pub fn new(path: Option<PathBuf>) -> Self {
        let approve_pending = path.as_deref().map(read_flag).unwrap_or(true);
        Self { approve_pending }
    }

    pub fn from_env() -> Self {
        Self::from_env_value(std::env::var_os(LAUNCHER_TOML_ENV))
    }

    pub fn from_env_value(value: Option<OsString>) -> Self {
        Self::new(value.filter(|v| !v.is_empty()).map(PathBuf::from))
    }
}

fn read_flag(path: &std::path::Path) -> bool {
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            tracing::info!(path = %path.display(), error = %e, "không đọc được file cấu hình, bật mục Duyệt TK");
            return true;
        }
    };
    match polym_toolcfg::parse(&src) {
        Ok(cfg) => cfg.features.get("approve_pending").copied().unwrap_or(true),
        Err(errors) => {
            tracing::warn!(path = %path.display(), errors = errors.len(), "file cấu hình có lỗi, bật mục Duyệt TK");
            true
        }
    }
}

impl FeatureSource for FileFeatureSource {
    fn approve_pending(&self) -> bool {
        self.approve_pending
    }
}
