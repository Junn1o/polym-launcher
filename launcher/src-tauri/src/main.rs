#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appearance;
mod commands;
#[cfg(windows)]
mod drives_win;
mod keystore;
mod logging;
#[cfg(target_os = "linux")]
mod rename_linux;
#[cfg(windows)]
mod rename_win;
mod settings;
#[cfg(windows)]
mod tools_win;
#[cfg(windows)]
mod transfer_win;
mod update_app;

use std::sync::Arc;

use polym_core::drives::worker::DrivesHandle;
#[cfg(windows)]
use polym_core::drives::worker::{DrivesDeps, RETRY_DELAYS};
use polym_core::features::SharedFeatures;
use polym_core::flow::supervisor::{Deps, Handle};
use polym_core::invite::client::InviteClient;
use polym_core::netbird::process::ProcessNetbirdCli;
use polym_core::onboard::OnboardClient;
use polym_core::private::PrivateClient;
use polym_core::site::Site;
use polym_core::tools::worker::ToolsHandle;
use polym_core::transfer::worker::TransferHandle;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WebviewWindowBuilder};

use crate::keystore::OsStore;
use crate::settings::Settings;

fn main() {
    // Debug builds open WebView2 to CDP on localhost for UI checks; release builds never do.
    #[cfg(debug_assertions)]
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        // SAFETY: first statement of main, before any other thread exists.
        unsafe { std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--remote-debugging-port=9222") };
    }
    let log_dir = logging::log_dir();
    let _ = std::fs::create_dir_all(&log_dir);
    let _log_guard = logging::init(&log_dir);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "khởi động launcher");

    // Run by the uninstaller before single-instance, so it never just wakes a running launcher.
    if std::env::args().any(|a| a == "--cleanup-drives") {
        cleanup_drives(&log_dir);
        std::process::exit(0);
    }

    let builder = tauri::Builder::default();
    // research R10: only Windows installs updates from the launcher.
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            let site = Site::default();
            let downloads = app.path().download_dir().unwrap_or_default();
            let settings =
                Arc::new(Settings::load(log_dir.with_file_name("settings.json")).with_downloads(downloads));
            let private = Arc::new(PrivateClient::new(&site.private_base));
            let private_base = site.private_base.clone();
            let features = Arc::new(SharedFeatures::default());
            let deps = Deps {
                cli: Arc::new(ProcessNetbirdCli::new(&site.domain)),
                onboard: Arc::new(OnboardClient::new(&site.onboard_base)),
                invites: Arc::new(InviteClient::new(&site.api_base)),
                features: features.clone(),
                private: private.clone(),
                store: Arc::new(OsStore { settings: Arc::clone(&settings) }),
                site,
            };
            let handle = {
                let _rt = tauri::async_runtime::handle().inner().enter();
                Handle::start(deps)
            };
            commands::forward_snapshots(app.handle().clone(), handle.subscribe());
            let drives = start_drives(&settings, private.clone(), &handle);
            if let Some(d) = &drives {
                commands::forward_drives(app.handle().clone(), d.subscribe());
            }
            let tools = drives.as_ref().and_then(|d| start_tools(&log_dir, d, &handle, features.clone()));
            if let Some(t) = &tools {
                commands::forward_tools(app.handle().clone(), t.subscribe());
                commands::forward_runs(app.handle().clone(), t.events());
            }
            let update =
                update_app::start(app.handle(), &log_dir, &settings, private.clone(), &private_base, &handle);
            commands::forward_update(app.handle().clone(), update.view());
            let transfers = drives.as_ref().and_then(|d| {
                start_transfers(
                    app.handle(),
                    &log_dir,
                    update.gate(settings.clone()),
                    private,
                    &handle,
                    d,
                    features,
                )
            });
            if let Some(t) = &transfers {
                commands::forward_transfers(app.handle().clone(), t.subscribe());
            }
            app.manage(commands::Ctx {
                handle,
                drives,
                tools,
                transfers,
                update,
                log_dir: log_dir.clone(),
                settings,
                rename: commands::RenameCtx::new(host_os()),
            });
            if let Some(w) = app.get_webview_window("main") {
                appearance::apply_effects(&w, &app.state::<commands::Ctx>().settings.appearance());
            }
            build_tray(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_ready,
            commands::app_quit,
            commands::background_get,
            commands::background_set,
            commands::pins_get,
            commands::pins_set,
            commands::appearance_get,
            commands::appearance_set,
            commands::appearance_caps,
            commands::login_start,
            commands::disconnect,
            commands::login_reopen_browser,
            commands::register_open,
            commands::register_cancel,
            commands::invite_lookup,
            commands::password_check,
            commands::rename_check,
            commands::rename_view,
            commands::rename_network,
            commands::rename_host,
            commands::rename_restart,
            commands::invite_accept,
            commands::pending_list,
            commands::pending_approve,
            commands::reset_open,
            commands::reset_cancel,
            commands::reset_options,
            commands::password_reset,
            commands::retry,
            commands::diagnostics_copy,
            commands::drives_reconnect,
            commands::drives_free_letters,
            commands::drives_change_letter,
            commands::drives_open,
            commands::drives_clear_conflict,
            commands::tools_get,
            commands::tools_refresh,
            commands::tool_run,
            commands::tool_icon,
            commands::tool_stop,
            commands::tool_runs,
            commands::run_log,
            commands::run_close,
            commands::run_seen,
            commands::transfers_get,
            commands::receive_set,
            commands::receive_dir_set,
            commands::receive_invite_dismiss,
            commands::transfer_directory,
            commands::transfer_send,
            commands::transfer_send_inbox,
            commands::inbox_save,
            commands::transfer_to_inbox,
            commands::inbox_skip,
            commands::transfer_resume,
            commands::transfer_retry_file,
            commands::transfer_cancel,
            commands::transfer_dismiss,
            commands::offer_answer,
            commands::transfer_history,
            commands::paths_inspect,
            commands::files_pick,
            commands::folder_pick,
            commands::reveal_path,
            commands::update_get,
            commands::update_check,
            commands::update_install,
            commands::update_seen,
            commands::update_blockers,
            commands::update_open_download,
            commands::download_page_open,
        ])
        .build(tauri::generate_context!())
        .expect("không khởi động được launcher")
        .run(|app, event| {
            // Closing the window drops the WebView; with background on, the launcher stays in the tray.
            // An explicit exit (tray "Thoát") carries a code and is never held back.
            if let RunEvent::ExitRequested { code: None, api, .. } = event
                && app.try_state::<commands::Ctx>().is_some_and(|c| c.settings.run_in_background())
            {
                api.prevent_exit();
            }
        });
}

#[cfg(windows)]
fn host_os() -> Arc<dyn polym_core::rename::HostOs> {
    Arc::new(rename_win::WinHostOs)
}

#[cfg(target_os = "linux")]
fn host_os() -> Arc<dyn polym_core::rename::HostOs> {
    Arc::new(rename_linux::LinuxHostOs)
}

#[cfg(windows)]
fn cleanup_drives(log_dir: &std::path::Path) {
    tracing::info!("gỡ cài đặt: dọn ổ mạng");
    let settings = Settings::load(log_dir.with_file_name("settings.json"));
    polym_core::drives::cleanup::cleanup(&drives_win::WinDriveOs, &settings);
}

#[cfg(not(windows))]
fn cleanup_drives(_: &std::path::Path) {}

// Network drives exist only on Windows (spec FR-040: hidden on Fedora).
#[cfg(windows)]
fn start_drives(
    settings: &Arc<Settings>,
    private: Arc<PrivateClient>,
    handle: &Handle,
) -> Option<DrivesHandle> {
    let deps = DrivesDeps {
        os: Arc::new(drives_win::WinDriveOs),
        config: settings.clone(),
        private,
        retry_delays: RETRY_DELAYS.to_vec(),
        // shortcut: dropping drives offline is off; a drive with open files stalls Explorer ~45 s (E2E 2026-12-09).
        offline_grace: None,
    };
    let _rt = tauri::async_runtime::handle().inner().enter();
    Some(DrivesHandle::start(deps, handle.subscribe()))
}

#[cfg(not(windows))]
fn start_drives(_: &Arc<Settings>, _: Arc<PrivateClient>, _: &Handle) -> Option<DrivesHandle> {
    None
}

// The tool panel needs the tool drive, which exists only on Windows (spec FR-050: hidden on Fedora).
#[cfg(windows)]
fn start_tools(
    log_dir: &std::path::Path,
    drives: &DrivesHandle,
    handle: &Handle,
    features: Arc<SharedFeatures>,
) -> Option<ToolsHandle> {
    use polym_core::tools::Platform;
    use polym_core::tools::worker::{READ_TIMEOUT, RELOAD_EVERY, ToolsDeps};

    let deps = ToolsDeps {
        fs: Arc::new(tools_win::WinToolFs),
        process: Arc::new(tools_win::WinProcessOs),
        cache: Arc::new(tools_win::FileCache { path: log_dir.with_file_name("tools").join("launcher.toml") }),
        on_features: {
            let handle = handle.clone();
            Box::new(move |f| {
                if features.set(f) {
                    handle.send(polym_core::flow::supervisor::Command::FeaturesChanged);
                }
            })
        },
        platform: Platform::Windows,
        reload_every: RELOAD_EVERY,
        read_timeout: READ_TIMEOUT,
        config_override: std::env::var_os(polym_core::features::LAUNCHER_TOML_ENV)
            .filter(|v| !v.is_empty())
            .map(Into::into),
        run_dir: log_dir.with_file_name("runs"),
    };
    let _rt = tauri::async_runtime::handle().inner().enter();
    Some(ToolsHandle::start(deps, drives.subscribe(), handle.subscribe()))
}

#[cfg(not(windows))]
fn start_tools(
    _: &std::path::Path,
    _: &DrivesHandle,
    _: &Handle,
    _: Arc<SharedFeatures>,
) -> Option<ToolsHandle> {
    None
}

// Sending files needs the receiver rules and the share drive of Windows (spec Clarify Q2: hidden on Fedora).
#[cfg(windows)]
fn start_transfers(
    app: &AppHandle,
    log_dir: &std::path::Path,
    settings: Arc<dyn polym_core::transfer::ReceiveSettings>,
    private: Arc<PrivateClient>,
    handle: &Handle,
    drives: &DrivesHandle,
    features: Arc<SharedFeatures>,
) -> Option<TransferHandle> {
    use polym_core::transfer::worker::{TransferConfig, TransferDeps};

    let deps = TransferDeps {
        os: Arc::new(transfer_win::WinReceiveOs),
        directory: private,
        settings,
        notify: Arc::new(transfer_win::TauriNotify { app: app.clone() }),
        features,
        state_dir: log_dir.with_file_name("transfers"),
        config: TransferConfig::default(),
    };
    let _rt = tauri::async_runtime::handle().inner().enter();
    Some(TransferHandle::spawn(deps, handle.subscribe(), drives.subscribe()))
}

#[cfg(not(windows))]
fn start_transfers(
    _: &AppHandle,
    _: &std::path::Path,
    _: Arc<dyn polym_core::transfer::ReceiveSettings>,
    _: Arc<PrivateClient>,
    _: &Handle,
    _: &DrivesHandle,
    _: Arc<SharedFeatures>,
) -> Option<TransferHandle> {
    None
}

// While receiving, the tray icon carries a green dot and says so (spec FR-012).
pub(crate) fn set_tray_receiving(app: &AppHandle, on: bool) {
    let Some(tray) = app.tray_by_id("main") else { return };
    let _ = tray.set_tooltip(Some(if on { "Polym — đang nhận file" } else { "Polym" }));
    if let Some(icon) = app.default_window_icon() {
        let _ = tray.set_icon(Some(if on { with_dot(icon) } else { icon.clone().to_owned() }));
    }
}

fn with_dot(icon: &tauri::image::Image<'_>) -> tauri::image::Image<'static> {
    let (w, h) = (icon.width(), icon.height());
    let mut rgba = icon.rgba().to_vec();
    let r = (w.min(h) as f32 * 0.22).max(2.0);
    let (cx, cy) = (w as f32 - r - 1.0, h as f32 - r - 1.0);
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if dx * dx + dy * dy <= r * r {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[0x1f, 0x8a, 0x4c, 0xff]);
            }
        }
    }
    tauri::image::Image::new_owned(rgba, w, h)
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Mở Polym", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Thoát", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Polym")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub(crate) fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let Some(cfg) = app.config().app.windows.first() else { return };
    match WebviewWindowBuilder::from_config(app, cfg).and_then(|b| b.build()) {
        Ok(w) => {
            if let Some(c) = app.try_state::<commands::Ctx>() {
                appearance::apply_effects(&w, &c.settings.appearance());
            }
            if let Some(t) = app.try_state::<commands::Ctx>().and_then(|c| c.tools.as_ref().map(|t| t.view()))
            {
                let _ = w.set_title(&t.ui.title);
            }
            let _ = w.set_focus();
        }
        Err(e) => tracing::warn!(error = %e, "không mở lại được cửa sổ"),
    }
}
