#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod logging;

use std::sync::Arc;

use polym_core::features::FileFeatureSource;
use polym_core::flow::supervisor::{Deps, Handle};
use polym_core::invite::client::InviteClient;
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
                invites: Arc::new(InviteClient::new(&site.api_base)),
                features: Arc::new(FileFeatureSource::from_env()),
                site,
            };
            let handle = {
                let _rt = tauri::async_runtime::handle().inner().enter();
                Handle::start(deps)
            };
            commands::forward_snapshots(app.handle().clone(), handle.subscribe());
            app.manage(commands::Ctx { handle, log_dir: log_dir.clone() });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_ready,
            commands::login_start,
            commands::login_reopen_browser,
            commands::register_open,
            commands::register_cancel,
            commands::invite_lookup,
            commands::password_check,
            commands::invite_accept,
            commands::pending_list,
            commands::pending_approve,
            commands::retry,
            commands::diagnostics_copy,
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được launcher");
}
