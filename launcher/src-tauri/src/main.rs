#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod logging;

use std::sync::Arc;

use polym_core::features::DefaultFeatures;
use polym_core::flow::supervisor::{self, Deps};
use polym_core::netbird::process::ProcessNetbirdCli;
use polym_core::onboard::OnboardClient;
use polym_core::site::Site;
use tauri::Manager;

fn main() {
    let log_dir = logging::log_dir();
    let _ = std::fs::create_dir_all(&log_dir);
    let _log_guard = logging::init(&log_dir);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "khởi động launcher");

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(move |app| {
            let site = Site::default();
            let deps = Deps {
                cli: Arc::new(ProcessNetbirdCli::new(&site.domain)),
                onboard: Arc::new(OnboardClient::new(&site.onboard_base)),
                features: Arc::new(DefaultFeatures),
                site,
            };
            let (tx, snapshot) = {
                let _rt = tauri::async_runtime::handle().inner().enter();
                supervisor::spawn(deps.clone())
            };
            commands::forward_snapshots(app.handle().clone(), snapshot.clone());
            app.manage(commands::Ctx { deps, tx, snapshot, log_dir: log_dir.clone() });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_ready,
            commands::login_start,
            commands::login_reopen_browser,
            commands::register_open,
            commands::register_cancel,
            commands::retry,
            commands::diagnostics_copy,
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được launcher");
}
