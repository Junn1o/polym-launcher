use std::path::PathBuf;

use polym_core::diag::{DiagnosticBundle, LOG_TAIL_LINES, read_log_tail};
use polym_core::error::LauncherError;
use polym_core::flow::state::Snapshot;
use polym_core::flow::supervisor::{Command, Deps};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::{mpsc, watch};

use crate::logging::latest_log_file;

pub const STATE_EVENT: &str = "state-changed";

pub struct Ctx {
    pub deps: Deps,
    pub tx: mpsc::UnboundedSender<Command>,
    pub snapshot: watch::Receiver<Snapshot>,
    pub log_dir: PathBuf,
}

impl Ctx {
    fn send(&self, c: Command) {
        let _ = self.tx.send(c);
    }
}

#[tauri::command]
pub fn app_ready(app: AppHandle, ctx: State<'_, Ctx>) {
    let snap = ctx.snapshot.borrow().clone();
    let _ = app.emit(STATE_EVENT, snap);
}

#[tauri::command]
pub fn login_start(ctx: State<'_, Ctx>) {
    ctx.send(Command::LoginStart);
}

#[tauri::command]
pub fn login_reopen_browser(app: AppHandle, ctx: State<'_, Ctx>) {
    let url = ctx.snapshot.borrow().login_url.clone();
    match url {
        Some(url) if is_site_url(&url, &ctx.deps.site.domain) => {
            if let Err(e) = app.opener().open_url(&url, None::<&str>) {
                tracing::warn!(error = %e, "không mở được trình duyệt, chạy lại đăng nhập");
                ctx.send(Command::RestartLogin);
            }
        }
        _ => ctx.send(Command::RestartLogin),
    }
}

fn is_site_url(url: &str, domain: &str) -> bool {
    url::Url::parse(url).ok().is_some_and(|u| {
        u.scheme() == "https" && u.host_str().is_some_and(|h| h.eq_ignore_ascii_case(domain))
    })
}

#[tauri::command]
pub fn register_open(ctx: State<'_, Ctx>) {
    ctx.send(Command::RegisterOpen);
}

#[tauri::command]
pub fn register_cancel(ctx: State<'_, Ctx>) {
    ctx.send(Command::RegisterCancel);
}

#[tauri::command]
pub fn retry(ctx: State<'_, Ctx>) {
    ctx.send(Command::Retry);
}

#[tauri::command]
pub async fn diagnostics_copy(
    app: AppHandle,
    ctx: State<'_, Ctx>,
    code: String,
) -> Result<(), LauncherError> {
    let log_tail =
        latest_log_file(&ctx.log_dir).map(|p| read_log_tail(&p, LOG_TAIL_LINES)).unwrap_or_default();
    let bundle = DiagnosticBundle {
        code,
        launcher_version: env!("CARGO_PKG_VERSION").to_string(),
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        netbird_version: ctx.deps.cli.version().await,
        log_tail,
    };
    app.clipboard().write_text(bundle.render()).map_err(|e| {
        tracing::warn!(error = %e, "không ghi được clipboard");
        LauncherError::ServerError
    })?;
    tracing::info!(code = %bundle.code, "đã copy thông tin gửi admin");
    Ok(())
}

pub fn forward_snapshots(app: AppHandle, mut rx: watch::Receiver<Snapshot>) {
    tauri::async_runtime::spawn(async move {
        while rx.changed().await.is_ok() {
            let snap = rx.borrow_and_update().clone();
            let _ = app.emit(STATE_EVENT, snap);
        }
    });
}
