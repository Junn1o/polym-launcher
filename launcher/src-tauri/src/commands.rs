use std::path::PathBuf;
use std::sync::Arc;

use polym_core::diag::{
    DiagnosticBundle, LOG_TAIL_LINES, config_line, drive_line, read_log_tail, rename_line, tool_line,
    transfer_line, update_line,
};
use polym_core::drives::worker::DrivesHandle;
use polym_core::drives::{DriveKind, DrivesSnapshot};
use polym_core::error::LauncherError;
use polym_core::flow::state::Snapshot;
use polym_core::flow::supervisor::{ApproveOrigin, Command, Handle};
use polym_core::invite::client::Invite;
use polym_core::onboard::PendingAccount;
use polym_core::recovery::ResetOptions;
use polym_core::rename::{HostOs, HostRenameOutcome, NetworkSync, RenameView, host_view, network_view};
use polym_core::secret::Secret;
use polym_core::tools::runs::{RunError, RunEvent, RunState, RunView};
use polym_core::tools::worker::ToolsHandle;
use polym_core::tools::{LogLine, ToolsView};
use polym_core::transfer::worker::TransferHandle;
use polym_core::transfer::{DirectoryView, TransfersView};
use polym_core::update::{UpdateHandle, UpdateView};
use polym_names::{NameKind, NameReport};
use polym_pwpolicy::PolicyReport;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::watch;

use crate::logging::latest_log_file;
use crate::settings::{Appearance, Settings};

pub const STATE_EVENT: &str = "state-changed";
pub const DRIVES_EVENT: &str = "drives-changed";
pub const TOOLS_EVENT: &str = "tools-changed";
pub const RUN_EVENT: &str = "tool-run";
pub const TRANSFERS_EVENT: &str = "transfers-changed";
pub const UPDATE_EVENT: &str = "update-changed";

pub struct Ctx {
    pub handle: Handle,
    pub drives: Option<DrivesHandle>,
    pub tools: Option<ToolsHandle>,
    pub transfers: Option<TransferHandle>,
    pub update: UpdateHandle,
    pub log_dir: PathBuf,
    pub settings: Arc<Settings>,
    pub rename: RenameCtx,
}

pub struct RenameCtx {
    pub os: Arc<dyn HostOs>,
    // One rename at a time: a second request while the first waits on UAC gets BUSY.
    pub busy: tokio::sync::Mutex<()>,
    // Network name that failed to follow a machine rename (FR-015); kept until the next successful save.
    pub unsynced: std::sync::Mutex<Option<String>>,
    pub last_win32: std::sync::Mutex<Option<u32>>,
}

impl RenameCtx {
    pub fn new(os: Arc<dyn HostOs>) -> Self {
        Self { os, busy: Default::default(), unsynced: Default::default(), last_win32: Default::default() }
    }
}

impl Ctx {
    fn send(&self, c: Command) {
        self.handle.send(c);
    }

    // specs/008 research R8: new work is refused while a required update is pending.
    fn unlocked(&self) -> Result<(), LauncherError> {
        if self.update.required() { Err(LauncherError::UpdateRequired) } else { Ok(()) }
    }
}

#[tauri::command]
pub fn app_ready(app: AppHandle, ctx: State<'_, Ctx>) {
    let _ = app.emit(STATE_EVENT, ctx.handle.snapshot());
    let _ = app.emit(DRIVES_EVENT, ctx.drives.as_ref().map(DrivesHandle::snapshot));
    let _ = app.emit(TOOLS_EVENT, tools_view(&ctx));
    let _ = app.emit(TRANSFERS_EVENT, transfers_view(&ctx));
    let _ = app.emit(UPDATE_EVENT, ctx.update.view().borrow().clone());
}

// Same exit as the tray's "Thoát" item.
#[tauri::command]
pub fn app_quit(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn background_get(ctx: State<'_, Ctx>) -> bool {
    ctx.settings.run_in_background()
}

#[tauri::command]
pub fn pins_get(ctx: State<'_, Ctx>) -> Option<Vec<String>> {
    ctx.settings.pinned_tools()
}

#[tauri::command]
pub fn pins_set(ids: Option<Vec<String>>, ctx: State<'_, Ctx>) {
    if let Err(e) = ctx.settings.set_pinned_tools(ids) {
        tracing::warn!(error = %e, "không lưu được công cụ ghim, chỉ áp dụng tới lúc thoát");
    }
}

#[tauri::command]
pub fn background_set(enabled: bool, ctx: State<'_, Ctx>) {
    if let Err(e) = ctx.settings.set_run_in_background(enabled) {
        tracing::warn!(error = %e, "không lưu được cài đặt chạy nền, chỉ áp dụng tới lúc thoát");
    }
}

#[tauri::command]
pub fn appearance_get(ctx: State<'_, Ctx>) -> Appearance {
    ctx.settings.appearance()
}

#[tauri::command]
pub fn appearance_set(appearance: Appearance, window: tauri::WebviewWindow, ctx: State<'_, Ctx>) {
    let appearance = appearance.sanitized();
    crate::appearance::apply_effects(&window, &appearance);
    if let Err(e) = ctx.settings.set_appearance(appearance) {
        tracing::warn!(error = %e, "không lưu được cài đặt giao diện, chỉ áp dụng tới lúc thoát");
    }
}

#[tauri::command]
pub fn appearance_caps() -> crate::appearance::Caps {
    crate::appearance::caps()
}

#[tauri::command]
pub fn login_start(ctx: State<'_, Ctx>) {
    ctx.send(Command::LoginStart);
}

#[tauri::command]
pub fn disconnect(ctx: State<'_, Ctx>) {
    ctx.send(Command::Disconnect);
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

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum RenameTarget {
    Network,
    Host,
}

impl RenameTarget {
    fn kind(self) -> NameKind {
        match self {
            RenameTarget::Network => NameKind::Network,
            RenameTarget::Host if cfg!(windows) => NameKind::Windows,
            RenameTarget::Host => NameKind::Linux,
        }
    }
}

#[tauri::command]
pub fn rename_check(kind: RenameTarget, name: String, current: Option<String>) -> NameReport {
    polym_names::check(kind.kind(), &name, current.as_deref())
}

// FR-030: launcher.toml can hide the rename screen; the commands refuse too.
fn rename_allowed(ctx: &Ctx) -> Result<(), LauncherError> {
    if tools_view(ctx).features.rename_desktop { Ok(()) } else { Err(LauncherError::RenameFailed) }
}

#[tauri::command]
pub async fn rename_view(ctx: State<'_, Ctx>) -> Result<RenameView, LauncherError> {
    rename_allowed(&ctx)?;
    let snap = ctx.handle.snapshot();
    let connected = snap.connected.is_some();
    let mut peer = snap.account.as_ref().map(|a| a.peer_name.clone());
    if connected {
        match ctx.handle.deps().private.me().await {
            Ok(account) => {
                peer = Some(account.peer_name.clone());
                ctx.send(Command::AccountLoaded(account));
            }
            Err(e) => tracing::warn!(code = e.code(), "không đọc được tên trong mạng"),
        }
    }
    let unsynced = ctx.rename.unsynced.lock().unwrap().clone();
    let os = Arc::clone(&ctx.rename.os);
    let host = tokio::task::spawn_blocking(move || host_view(os.as_ref()))
        .await
        .map_err(|_| LauncherError::RenameFailed)?;
    Ok(RenameView { network: network_view(connected, peer.as_deref(), unsynced.as_deref()), host })
}

#[derive(Serialize)]
pub struct Renamed {
    name: String,
}

fn account_renamed(ctx: &Ctx, name: &str) {
    if let Some(account) = ctx.handle.snapshot().account {
        ctx.send(Command::AccountLoaded(account.with_peer_name(name)));
    }
}

#[tauri::command]
pub async fn rename_network(ctx: State<'_, Ctx>, name: String) -> Result<Renamed, LauncherError> {
    rename_allowed(&ctx)?;
    let _busy = ctx.rename.busy.try_lock().map_err(|_| LauncherError::Busy)?;
    let current = ctx.handle.snapshot().account.map(|a| a.peer_name).filter(|n| !n.is_empty());
    let private = Arc::clone(&ctx.handle.deps().private);
    let name = polym_core::rename::rename_network(private.as_ref(), current.as_deref(), &name).await?;
    ctx.rename.unsynced.lock().unwrap().take();
    account_renamed(&ctx, &name);
    Ok(Renamed { name })
}

#[tauri::command]
pub async fn rename_host(ctx: State<'_, Ctx>, name: String) -> Result<HostRenameOutcome, LauncherError> {
    rename_allowed(&ctx)?;
    let _busy = ctx.rename.busy.try_lock().map_err(|_| LauncherError::Busy)?;
    let connected = ctx.handle.snapshot().connected.is_some();
    let private = Arc::clone(&ctx.handle.deps().private);
    let os = Arc::clone(&ctx.rename.os);
    let result = polym_core::rename::rename_host(os.as_ref(), private.as_ref(), connected, &name).await;
    *ctx.rename.last_win32.lock().unwrap() = result.as_ref().err().and_then(|f| f.win32);
    let out = result.map_err(|f| f.error)?;
    match &out.network {
        NetworkSync::Synced(n) => {
            ctx.rename.unsynced.lock().unwrap().take();
            account_renamed(&ctx, n);
        }
        NetworkSync::Failed(_) => {
            *ctx.rename.unsynced.lock().unwrap() = Some(polym_names::sync_name(&out.name));
        }
        NetworkSync::Skipped => {}
    }
    Ok(out)
}

#[tauri::command]
pub async fn rename_restart(ctx: State<'_, Ctx>) -> Result<(), LauncherError> {
    rename_allowed(&ctx)?;
    let os = Arc::clone(&ctx.rename.os);
    os.restart().await
}

#[derive(Deserialize)]
pub struct RenameDiag {
    host: bool,
    name: String,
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
    ctx.unlocked().map_err(RunError::new)?;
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

fn transfers_view(ctx: &Ctx) -> TransfersView {
    ctx.transfers.as_ref().map(|t| t.subscribe().borrow().clone()).unwrap_or_default()
}

fn transfers(ctx: &Ctx) -> Result<TransferHandle, LauncherError> {
    ctx.transfers.clone().ok_or(LauncherError::P2pNotReceiving)
}

#[tauri::command]
pub fn transfers_get(ctx: State<'_, Ctx>) -> TransfersView {
    transfers_view(&ctx)
}

#[tauri::command]
pub async fn receive_set(ctx: State<'_, Ctx>, on: bool) -> Result<(), LauncherError> {
    transfers(&ctx)?.set_receiving(on).await
}

#[tauri::command]
pub fn receive_dir_set(ctx: State<'_, Ctx>, path: Option<PathBuf>) -> Result<(), LauncherError> {
    transfers(&ctx)?.set_receive_dir(path);
    Ok(())
}

#[tauri::command]
pub fn receive_invite_dismiss(ctx: State<'_, Ctx>) -> Result<(), LauncherError> {
    transfers(&ctx)?.dismiss_invite();
    Ok(())
}

#[tauri::command]
pub async fn transfer_directory(ctx: State<'_, Ctx>) -> Result<DirectoryView, LauncherError> {
    transfers(&ctx)?.directory().await
}

#[tauri::command]
pub async fn transfer_send(
    ctx: State<'_, Ctx>,
    peer_id: String,
    paths: Vec<PathBuf>,
) -> Result<String, LauncherError> {
    ctx.unlocked()?;
    transfers(&ctx)?.send(&peer_id, paths).await
}

#[tauri::command]
pub async fn transfer_send_inbox(
    ctx: State<'_, Ctx>,
    user_id: String,
    paths: Vec<PathBuf>,
) -> Result<String, LauncherError> {
    ctx.unlocked()?;
    transfers(&ctx)?.send_inbox(&user_id, paths).await
}

#[tauri::command]
pub async fn transfer_to_inbox(ctx: State<'_, Ctx>, transfer_id: String) -> Result<String, LauncherError> {
    transfers(&ctx)?.to_inbox(&transfer_id).await
}

#[tauri::command]
pub async fn inbox_save(ctx: State<'_, Ctx>, batch_ids: Vec<String>) -> Result<String, LauncherError> {
    ctx.unlocked()?;
    transfers(&ctx)?.inbox_save(batch_ids).await
}

#[tauri::command]
pub fn inbox_skip(ctx: State<'_, Ctx>) -> Result<(), LauncherError> {
    transfers(&ctx)?.inbox_skip();
    Ok(())
}

#[tauri::command]
pub async fn transfer_resume(ctx: State<'_, Ctx>, transfer_id: String) -> Result<(), LauncherError> {
    ctx.unlocked()?;
    transfers(&ctx)?.resume(&transfer_id).await
}

#[tauri::command]
pub async fn transfer_retry_file(
    ctx: State<'_, Ctx>,
    transfer_id: String,
    index: usize,
) -> Result<String, LauncherError> {
    transfers(&ctx)?.retry_file(&transfer_id, index).await
}

#[tauri::command]
pub async fn transfer_cancel(ctx: State<'_, Ctx>, transfer_id: String) -> Result<(), LauncherError> {
    transfers(&ctx)?.cancel(&transfer_id).await;
    Ok(())
}

#[tauri::command]
pub fn transfer_dismiss(ctx: State<'_, Ctx>, transfer_id: String) -> Result<(), LauncherError> {
    transfers(&ctx)?.dismiss(&transfer_id);
    Ok(())
}

#[tauri::command]
pub fn transfer_history(ctx: State<'_, Ctx>) -> Vec<polym_core::transfer::store::HistoryEntry> {
    ctx.transfers.as_ref().map(TransferHandle::history).unwrap_or_default()
}

#[tauri::command]
pub fn offer_answer(ctx: State<'_, Ctx>, offer_id: u64, accept: bool) -> Result<(), LauncherError> {
    transfers(&ctx)?.answer(offer_id, accept);
    Ok(())
}

#[derive(Serialize)]
pub struct PickedFile {
    path: PathBuf,
    name: String,
    size: u64,
}

#[derive(Serialize)]
pub struct Picked {
    files: Vec<PickedFile>,
    folders: Vec<String>,
}

fn inspect(paths: Vec<PathBuf>) -> Picked {
    let mut out = Picked { files: Vec::new(), folders: Vec::new() };
    for p in paths {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        match std::fs::metadata(&p) {
            Ok(m) if m.is_dir() => out.folders.push(name),
            Ok(m) => out.files.push(PickedFile { path: p, name, size: m.len() }),
            Err(_) => {}
        }
    }
    out
}

// Splits dropped paths into files to send and folders to refuse (spec FR-020).
#[tauri::command]
pub async fn paths_inspect(paths: Vec<PathBuf>) -> Picked {
    tauri::async_runtime::spawn_blocking(move || inspect(paths))
        .await
        .unwrap_or(Picked { files: Vec::new(), folders: Vec::new() })
}

#[tauri::command]
pub async fn files_pick(app: AppHandle) -> Picked {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let picked =
            app.dialog().file().set_title("Chọn file để gửi").blocking_pick_files().unwrap_or_default();
        inspect(picked.into_iter().filter_map(|f| f.into_path().ok()).collect())
    })
    .await
    .unwrap_or(Picked { files: Vec::new(), folders: Vec::new() })
}

#[tauri::command]
pub async fn folder_pick(app: AppHandle) -> Option<PathBuf> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog().file().set_title("Chọn thư mục lưu file nhận").blocking_pick_folder()?.into_path().ok()
    })
    .await
    .ok()
    .flatten()
}

// Opens a folder, or shows a file selected in its folder; gone means FILE_GONE (spec US5 #2).
#[tauri::command]
pub fn reveal_path(app: AppHandle, path: PathBuf) -> Result<(), LauncherError> {
    let res = if path.is_dir() {
        app.opener().open_path(path.to_string_lossy(), None::<&str>)
    } else if path.is_file() {
        app.opener().reveal_item_in_dir(&path)
    } else {
        return Err(LauncherError::FileGone);
    };
    res.map_err(|e| {
        tracing::warn!(error = %e, "không mở được thư mục");
        LauncherError::FileGone
    })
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
#[allow(clippy::too_many_arguments)]
pub async fn diagnostics_copy(
    app: AppHandle,
    ctx: State<'_, Ctx>,
    code: String,
    drive: Option<DriveKind>,
    tool: Option<ToolRef>,
    tool_config: Option<bool>,
    transfer: Option<String>,
    update: Option<bool>,
    rename: Option<RenameDiag>,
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
    let transfer = transfer.and_then(|id| {
        let view = transfers_view(&ctx);
        let t = view.active.into_iter().find(|t| t.id == id)?;
        let sending = t.direction == polym_core::transfer::Direction::Send;
        Some(transfer_line(sending, &t.user_name, t.files.len(), t.total, t.error.map(|e| e.code())))
    });
    let update = update.filter(|on| *on).map(|_| {
        let v = ctx.update.view().borrow().clone();
        update_line(&v.current, v.available.as_ref().map(|a| a.version.as_str()), v.error.map(|e| e.code()))
    });
    let rename = rename.map(|r| {
        let win32 = if r.host { *ctx.rename.last_win32.lock().unwrap() } else { None };
        rename_line(r.host, &r.name, Some(&code), win32)
    });
    let details =
        [drive, tool, config, transfer, update, rename].into_iter().flatten().collect::<Vec<_>>().join("\n");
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

pub fn forward_transfers(app: AppHandle, mut rx: watch::Receiver<TransfersView>) {
    tauri::async_runtime::spawn(async move {
        while rx.changed().await.is_ok() {
            let view = rx.borrow_and_update().clone();
            let _ = app.emit(TRANSFERS_EVENT, view);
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

#[tauri::command]
pub fn update_get(ctx: State<'_, Ctx>) -> UpdateView {
    ctx.update.view().borrow().clone()
}

#[tauri::command]
pub async fn update_check(ctx: State<'_, Ctx>) -> Result<UpdateView, LauncherError> {
    let u = ctx.update.clone();
    u.check_now().await
}

#[tauri::command]
pub async fn update_install(ctx: State<'_, Ctx>) -> Result<(), LauncherError> {
    let u = ctx.update.clone();
    let current = u.view().borrow().current.clone();
    if let Err(e) = ctx.settings.set_updated_from(&current) {
        tracing::warn!(error = %e, "không ghi được dấu cập nhật");
    }
    u.install().await
}

#[tauri::command]
pub fn update_seen(ctx: State<'_, Ctx>) {
    ctx.update.seen();
}

#[derive(Serialize)]
pub struct Blockers {
    transfers: Vec<String>,
    tools: Vec<String>,
}

// specs/008 FR-033: what an install would interrupt, listed before the user confirms.
#[tauri::command]
pub fn update_blockers(ctx: State<'_, Ctx>) -> Blockers {
    use polym_core::transfer::{Direction, State as T};
    let transfers = transfers_view(&ctx)
        .active
        .into_iter()
        .filter(|t| {
            matches!(
                t.state,
                T::Preparing | T::WaitingAccept | T::Sending | T::Receiving | T::Reconnecting | T::Copying
            )
        })
        .map(|t| {
            let what = if t.direction == Direction::Send { "Gửi file cho" } else { "Nhận file từ" };
            format!("{what} {}", t.user_name)
        })
        .collect();
    let tools = ctx
        .tools
        .as_ref()
        .map(ToolsHandle::list_runs)
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.console && matches!(r.state, RunState::Starting | RunState::Running))
        .map(|r| r.tool_name)
        .collect();
    Blockers { transfers, tools }
}

#[tauri::command]
pub fn download_page_open(app: AppHandle, ctx: State<'_, Ctx>) {
    let url = format!("https://{}/polym/download/", ctx.handle.deps().site.domain);
    if let Err(e) = app.opener().open_url(url, None::<&str>) {
        tracing::warn!(error = %e, "không mở được trình duyệt");
    }
}

// specs/008 research R10: Fedora downloads the RPM in the browser.
#[tauri::command]
pub fn update_open_download(app: AppHandle, ctx: State<'_, Ctx>) -> Result<(), LauncherError> {
    let url = ctx.update.view().borrow().fedora_url.clone().ok_or(LauncherError::UpdateInstall)?;
    app.opener().open_url(url, None::<&str>).map_err(|e| {
        tracing::warn!(error = %e, "không mở được trình duyệt");
        LauncherError::UpdateInstall
    })
}

// Forwards the update view. A version found only by the periodic check is announced once by a toast (FR-012);
// a required update re-applies the receive switch so the listener stops (research R8).
pub fn forward_update(app: AppHandle, mut rx: watch::Receiver<UpdateView>) {
    use tauri_plugin_notification::NotificationExt;
    tauri::async_runtime::spawn(async move {
        let mut toasted = String::new();
        let mut was_required = false;
        while rx.changed().await.is_ok() {
            let view = rx.borrow_and_update().clone();
            if let Some(a) = view.available.as_ref() {
                if !view.prompt && !a.required && a.version != toasted {
                    toasted.clone_from(&a.version);
                    let body = format!("Có bản mới {}", a.version);
                    if let Err(e) = app.notification().builder().title("Polym").body(body).show() {
                        tracing::warn!(error = %e, "không hiện được thông báo");
                    }
                }
                if a.required && !was_required {
                    was_required = true;
                    if let Some(ctx) = app.try_state::<Ctx>()
                        && let Some(t) = ctx.transfers.clone()
                    {
                        let on = polym_core::transfer::ReceiveSettings::receive_files(&*ctx.settings);
                        if let Err(e) = t.set_receiving(on).await {
                            tracing::warn!(error = %e, "không áp lại công tắc nhận file");
                        }
                    }
                }
            }
            let _ = app.emit(UPDATE_EVENT, view);
        }
    });
}
