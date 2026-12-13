use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use polym_core::error::LauncherError;
use polym_core::flow::supervisor::Handle;
use polym_core::private::PrivateClient;
use polym_core::update::{Installer, UpdateConfig, UpdateDeps, UpdateHandle, UpdateOs, Version};
use tauri::AppHandle;

use crate::settings::Settings;

pub struct AppInstaller {
    #[cfg_attr(not(windows), allow(dead_code))]
    pub app: AppHandle,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub endpoint: url::Url,
}

// research R1/R7: the plugin re-checks the signature, runs the NSIS installer in passive mode and exits the app.
#[cfg(windows)]
#[async_trait]
impl Installer for AppInstaller {
    async fn install(&self, version: &Version, package: &Path) -> Result<(), LauncherError> {
        use tauri_plugin_updater::UpdaterExt;

        let fail = |what: &str, e: &dyn std::fmt::Display| {
            tracing::warn!(error = %e, "{what}");
            LauncherError::UpdateInstall
        };
        let updater = self
            .app
            .updater_builder()
            .endpoints(vec![self.endpoint.clone()])
            .map_err(|e| fail("không đặt được địa chỉ cập nhật", &e))?
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| fail("không tạo được trình cập nhật", &e))?;
        let update = updater
            .check()
            .await
            .map_err(|e| fail("trình cập nhật không đọc được manifest", &e))?
            .ok_or_else(|| fail("trình cập nhật không thấy bản mới", &"none"))?;
        if update.version != version.to_string() {
            tracing::warn!(want = %version, got = %update.version, "manifest đổi phiên bản trong lúc cài");
            return Err(LauncherError::UpdateInstall);
        }
        let bytes = tokio::fs::read(package).await.map_err(|e| fail("không đọc được gói cập nhật", &e))?;
        update.install(bytes).map_err(|e| fail("không chạy được bộ cài cập nhật", &e))
    }
}

// research R10: Fedora only reports new versions; nothing is installed from the launcher.
#[cfg(not(windows))]
#[async_trait]
impl Installer for AppInstaller {
    async fn install(&self, _: &Version, _: &Path) -> Result<(), LauncherError> {
        Err(LauncherError::UpdateInstall)
    }
}

pub struct AppOs;

impl UpdateOs for AppOs {
    #[cfg(windows)]
    fn free_space(&self, dir: &Path) -> std::io::Result<u64> {
        polym_core::transfer::ReceiveOs::free_space(&crate::transfer_win::WinReceiveOs, dir)
    }

    #[cfg(not(windows))]
    fn free_space(&self, _: &Path) -> std::io::Result<u64> {
        Ok(u64::MAX)
    }
}

pub fn start(
    app: &AppHandle,
    log_dir: &Path,
    settings: &Settings,
    private: Arc<PrivateClient>,
    private_base: &str,
    handle: &Handle,
) -> UpdateHandle {
    let current = app.package_info().version.clone();
    let mut cfg = UpdateConfig::new(log_dir.with_file_name("updates"), current.clone());
    cfg.just_updated = settings.take_updated_from(&current.to_string());
    let endpoint = url::Url::parse(&format!("{}/release", private_base.trim_end_matches('/')))
        .expect("private base is a valid URL");
    let deps = UpdateDeps {
        source: private,
        os: Arc::new(AppOs),
        installer: Arc::new(AppInstaller { app: app.clone(), endpoint }),
    };
    let _rt = tauri::async_runtime::handle().inner().enter();
    UpdateHandle::spawn(cfg, deps, handle.subscribe())
}
