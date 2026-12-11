use std::path::PathBuf;
use std::sync::Arc;

use polym_core::diag::{DiagnosticBundle, LOG_TAIL_LINES, config_line, drive_line, read_log_tail, tool_line};
use polym_core::drives::worker::DrivesHandle;
use polym_core::drives::{DriveKind, DrivesSnapshot};
use polym_core::error::LauncherError;
use polym_core::flow::state::Snapshot;
use polym_core::flow::supervisor::{ApproveOrigin, Command, Handle};
use polym_core::invite::client::Invite;
use polym_core::onboard::PendingAccount;
use polym_core::recovery::ResetOptions;
use polym_core::secret::Secret;
use polym_core::tools::runs::{RunError, RunEvent, RunState, RunView};
use polym_core::tools::worker::ToolsHandle;
use polym_core::tools::{LogLine, ToolsView};
use polym_pwpolicy::PolicyReport;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::watch;

use crate::logging::latest_log_file;
use crate::settings::Settings;

pub const STATE_EVENT: &str = "state-changed";
pub const DRIVES_EVENT: &str = "drives-changed";
pub const TOOLS_EVENT: &str = "tools-changed";
pub const RUN_EVENT: &str = "tool-run";

pub struct Ctx {
    pub handle: Handle,
    pub drives: Option<DrivesHandle>,
    pub tools: Option<ToolsHandle>,
    pub log_dir: PathBuf,
    pub settings: Arc<Settings>,
}

impl Ctx {
    fn send(&self, c: Command) {
        self.handle.send(c);
    }
}

#[tauri::command]
pub fn app_ready(app: AppHandle, ctx: State<'_, Ctx>) {
    let _ = app.emit(STATE_EVENT, ctx.handle.snapshot());
    let _ = app.emit(DRIVES_EVENT, ctx.drives.as_ref().map(DrivesHandle::snapshot));
    let _ = app.emit(TOOLS_EVENT, tools_view(&ctx));
}

#[tauri::command]
pub fn background_get(ctx: State<'_, Ctx>) -> bool {
    ctx.settings.run_in_background()
}

#[tauri::command]
pub fn background_set(enabled: bool, ctx: State<'_, Ctx>) {
    if let Err(e) = ctx.settings.set_run_in_background(enabled) {
        tracing::warn!(error = %e, "không lưu được cài đặt chạy nền, chỉ áp dụng tới lúc thoát");
    }
}

#[tauri::command]
pub fn login_start(ctx: State<'_, Ctx>) {
    ctx.send(Command::LoginStart);
}

#[tauri::command]
pub fn login_reopen_browser(app: AppHandle, ctx: State<'_, Ctx>) {
    let url = ctx.handle.snapshot().login_url;
    match url {
        Some(url) if is_site_url(&url, &ctx.handle.deps().site.domain) => {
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
pub async fn invite_lookup(ctx: State<'_, Ctx>, input: String) -> Result<Invite, LauncherError> {
    ctx.handle.invite_lookup(&input).await
}

// The arguments are deliberately not logged: they hold the password being typed.
#[tauri::command]
pub fn password_check(password: Secret, confirm: Secret) -> PolicyReport {
    polym_pwpolicy::evaluate(password.expose(), confirm.expose())
}

#[derive(Serialize)]
pub struct Accepted {
    email: String,
}

#[tauri::command]
pub async fn invite_accept(
    ctx: State<'_, Ctx>,
    input: String,
    password: Secret,
    confirm: Secret,
) -> Result<Accepted, LauncherError> {
    let email = ctx.handle.invite_accept(&input, password, confirm).await?;
    Ok(Accepted { email })
}

#[tauri::command]
pub async fn pending_list(ctx: State<'_, Ctx>) -> Result<Vec<PendingAccount>, LauncherError> {
    ctx.handle.pending_list().await
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Auto,
    Menu,
}

#[tauri::command]
pub async fn pending_approve(
    ctx: State<'_, Ctx>,
    user_id: String,
    origin: Origin,
) -> Result<(), LauncherError> {
    let origin = match origin {
        Origin::Auto => ApproveOrigin::Auto,
        Origin::Menu => ApproveOrigin::Menu,
    };
    ctx.handle.pending_approve(&user_id, origin).await
}

#[tauri::command]
pub fn reset_open(ctx: State<'_, Ctx>) {
    ctx.send(Command::ResetOpen);
}

#[tauri::command]
pub fn reset_cancel(ctx: State<'_, Ctx>) {
    ctx.send(Command::ResetCancel);
}

#[tauri::command]
pub fn reset_options(ctx: State<'_, Ctx>) -> ResetOptions {
    ctx.handle.reset_options()
}

// The arguments are deliberately not logged: they hold the new password.
#[tauri::command]
pub async fn password_reset(
    ctx: State<'_, Ctx>,
    email: Option<String>,
    password: Secret,
    confirm: Secret,
) -> Result<(), LauncherError> {
    ctx.handle.password_reset(email, password, confirm).await
}

fn drives(ctx: &Ctx) -> Result<&DrivesHandle, LauncherError> {
    ctx.drives.as_ref().ok_or(LauncherError::ServerError)
}

#[tauri::command]
pub fn drives_reconnect(ctx: State<'_, Ctx>, kind: Option<DriveKind>) -> Result<(), LauncherError> {
    drives(&ctx)?.reconnect(kind);
    Ok(())
}

#[tauri::command]
pub async fn drives_free_letters(ctx: State<'_, Ctx>) -> Result<Vec<char>, LauncherError> {
    let d = drives(&ctx)?.clone();
    tauri::async_runtime::spawn_blocking(move || d.free_letters())
        .await
        .map_err(|_| LauncherError::ServerError)
}

#[tauri::command]
pub async fn drives_change_letter(
    ctx: State<'_, Ctx>,
    kind: DriveKind,
    letter: char,
) -> Result<(), LauncherError> {
    drives(&ctx)?.change_letter(kind, letter).await
}

#[tauri::command]
pub fn drives_open(app: AppHandle, ctx: State<'_, Ctx>, kind: DriveKind) -> Result<(), LauncherError> {
    let letter = drives(&ctx)?.snapshot().get(kind).letter;
    app.opener().open_path(format!("{letter}:\\"), None::<&str>).map_err(|e| {
        tracing::warn!(error = %e, "không mở được ổ");
        LauncherError::ServerError
    })
}

#[tauri::command]
pub fn drives_clear_conflict(ctx: State<'_, Ctx>) -> Result<(), LauncherError> {
    drives(&ctx)?.clear_conflict();
    Ok(())
}

fn tools_view(ctx: &Ctx) -> ToolsView {
    ctx.tools.as_ref().map(ToolsHandle::view).unwrap_or_else(ToolsView::unsupported)
}

#[tauri::command]
pub fn tools_get(ctx: State<'_, Ctx>) -> ToolsView {
    tools_view(&ctx)
}

#[tauri::command]
pub fn tools_refresh(ctx: State<'_, Ctx>) {
    if let Some(t) = &ctx.tools {
        t.refresh();
    }
}

fn tools(ctx: &Ctx) -> Result<&ToolsHandle, RunError> {
    ctx.tools.as_ref().ok_or(RunError::new(LauncherError::ToolDriveNotReady))
}

#[tauri::command]
pub async fn tool_run(ctx: State<'_, Ctx>, id: String) -> Result<u64, RunError> {
    let t = tools(&ctx)?.clone();
    t.run(&id).await
}

#[tauri::command]
pub async fn tool_icon(ctx: State<'_, Ctx>, id: String) -> Result<tauri::ipc::Response, LauncherError> {
    let t = ctx.tools.clone().ok_or(LauncherError::ToolEntryMissing)?;
    t.icon(&id).await.map(tauri::ipc::Response::new).ok_or(LauncherError::ToolEntryMissing)
}

// The window title follows `ui.title` of launcher.toml (spec FR-010).
pub fn apply_title(app: &AppHandle, title: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_title(title);
    }
}

#[tauri::command]
pub fn tool_stop(ctx: State<'_, Ctx>, run_id: u64) {
    if let Some(t) = &ctx.tools {
        t.stop(run_id);
    }
}

#[tauri::command]
pub fn tool_runs(ctx: State<'_, Ctx>) -> Vec<RunView> {
    ctx.tools.as_ref().map(ToolsHandle::list_runs).unwrap_or_default()
}

#[tauri::command]
pub fn run_log(ctx: State<'_, Ctx>, run_id: u64) -> Vec<LogLine> {
    ctx.tools.as_ref().map(|t| t.run_log(run_id)).unwrap_or_default()
}

#[tauri::command]
pub fn run_close(ctx: State<'_, Ctx>, run_id: u64) {
    if let Some(t) = &ctx.tools {
        t.close_run(run_id);
    }
}

#[tauri::command]
pub fn run_seen(ctx: State<'_, Ctx>, run_id: u64) {
    if let Some(t) = &ctx.tools {
        t.mark_seen(run_id);
    }
}

#[tauri::command]
pub fn retry(ctx: State<'_, Ctx>) {
    ctx.send(Command::Retry);
}

#[derive(Deserialize)]
pub struct ToolRef {
    id: String,
    run_id: u64,
}

#[tauri::command]
pub async fn diagnostics_copy(
    app: AppHandle,
    ctx: State<'_, Ctx>,
    code: String,
    drive: Option<DriveKind>,
    tool: Option<ToolRef>,
    tool_config: Option<bool>,
) -> Result<(), LauncherError> {
    let drive = drive.zip(ctx.drives.as_ref()).map(|(kind, d)| {
        let snap = d.snapshot();
        let status = snap.get(kind);
        let ip = snap.server.as_ref().map(|s| s.ip.clone());
        drive_line(status.letter, kind.share(), ip.as_deref(), status.error.and_then(|e| e.win32))
    });
    let tool = tool.zip(ctx.tools.as_ref()).map(|(t, h)| {
        let run = h.list_runs().into_iter().find(|r| r.id == t.run_id);
        let (code, tail) = run.map(|r| (r.exit_code, r.stderr_tail)).unwrap_or_default();
        tool_line(&t.id, code, &tail)
    });
    let config = tool_config
        .filter(|on| *on)
        .and_then(|_| ctx.tools.as_ref()?.view().config_error)
        .map(|e| config_line(&e.lines));
    let details = [drive, tool, config].into_iter().flatten().collect::<Vec<_>>().join("\n");
    let log_tail =
        latest_log_file(&ctx.log_dir).map(|p| read_log_tail(&p, LOG_TAIL_LINES)).unwrap_or_default();
    let bundle = DiagnosticBundle {
        code,
        launcher_version: env!("CARGO_PKG_VERSION").to_string(),
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        netbird_version: ctx.handle.deps().cli.version().await,
        details: (!details.is_empty()).then_some(details),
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

pub fn forward_drives(app: AppHandle, mut rx: watch::Receiver<DrivesSnapshot>) {
    tauri::async_runtime::spawn(async move {
        while rx.changed().await.is_ok() {
            let snap = rx.borrow_and_update().clone();
            let _ = app.emit(DRIVES_EVENT, Some(snap));
        }
    });
}

pub fn forward_tools(app: AppHandle, mut rx: watch::Receiver<ToolsView>) {
    tauri::async_runtime::spawn(async move {
        let mut title = String::new();
        loop {
            let view = rx.borrow_and_update().clone();
            if view.ui.title != title {
                title.clone_from(&view.ui.title);
                apply_title(&app, &title);
            }
            let _ = app.emit(TOOLS_EVENT, view);
            if rx.changed().await.is_err() {
                break;
            }
        }
    });
}

// A hidden tool failing while nobody looks at Polym gets a Windows toast; the unseen failure also waits in the
// window for the next time it opens (research.md R9: a click on the toast is not caught).
fn toast_failure(app: &AppHandle, run: &RunView) {
    use tauri_plugin_notification::NotificationExt;
    if run.state != RunState::Failed || run.console {
        return;
    }
    let shown = app
        .get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false));
    if shown {
        return;
    }
    let sent = app
        .notification()
        .builder()
        .title(format!("{} gặp lỗi", run.tool_name))
        .body("Mở Polym để xem chi tiết.")
        .show();
    if let Err(e) = sent {
        tracing::warn!(error = %e, "không hiện được thông báo");
    }
}

pub fn forward_runs(app: AppHandle, mut rx: tokio::sync::broadcast::Receiver<RunEvent>) {
    use tokio::sync::broadcast::error::RecvError;
    tauri::async_runtime::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(event) => {
                    if let RunEvent::Ended { run } = &event {
                        toast_failure(&app, run);
                    }
                    let _ = app.emit(RUN_EVENT, event);
                }
                Err(RecvError::Lagged(n)) => tracing::warn!(skipped = n, "bỏ qua sự kiện công cụ"),
                Err(RecvError::Closed) => break,
            }
        }
    });
}
