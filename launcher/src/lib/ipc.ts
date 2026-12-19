import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type ErrorCode =
  | "NOT_INVITE"
  | "INVITE_EXPIRED"
  | "INVITE_INVALID"
  | "EMAIL_TAKEN"
  | "WEAK_PASSWORD"
  | "NO_NETWORK"
  | "SERVER_ERROR"
  | "NETBIRD_NOT_INSTALLED"
  | "NETBIRD_CLI_FAILED"
  | "LOGIN_TIMEOUT"
  | "LOGIN_FAILED"
  | "ACCOUNT_BLOCKED"
  | "ONBOARD_UNREACHABLE"
  | "APPROVE_NOT_FOUND"
  | "APPROVE_NOT_PENDING"
  | "APPROVED_STILL_PENDING"
  | "UPSTREAM_UNAVAILABLE"
  | "BUSY"
  | "INVALID_KEY"
  | "ADMIN_RESET_FORBIDDEN"
  | "NOT_LOCAL_USER"
  | "NO_RECOVERY_KEY"
  | "SMB_UNREACHABLE"
  | "SMB_AUTH"
  | "DRIVE_LETTER_TAKEN"
  | "SMB_CONFLICT"
  | "DRIVE_IN_USE"
  | "SMB_DENIED"
  | "SMB_SECURITY"
  | "SMB_OTHER"
  | "DRIVE_ELEVATED"
  | "TOOL_DRIVE_NOT_READY"
  | "TOOL_RUNTIME_MISSING"
  | "TOOL_ENTRY_MISSING"
  | "TOOL_START_FAILED"
  | "TOOL_FAILED"
  | "P2P_UNREACHABLE"
  | "P2P_DECLINED"
  | "P2P_TIMEOUT"
  | "P2P_NOT_RECEIVING"
  | "P2P_NO_SPACE"
  | "P2P_HASH_MISMATCH"
  | "P2P_INTERRUPTED"
  | "P2P_FILE_CHANGED"
  | "P2P_FILE_READ"
  | "P2P_PORT_BUSY"
  | "P2P_OLD_VERSION"
  | "P2P_BUSY"
  | "INBOX_NOT_READY"
  | "INBOX_WRITE"
  | "INBOX_HASH_MISMATCH"
  | "FILE_GONE"
  | "UPDATE_DOWNLOAD"
  | "UPDATE_DISK_FULL"
  | "UPDATE_SIGNATURE"
  | "UPDATE_INSTALL"
  | "UPDATE_REQUIRED"
  | "NAME_TAKEN"
  | "RENAME_CANCELLED"
  | "RENAME_ELEVATION_BLOCKED"
  | "RENAME_DOMAIN_JOINED"
  | "RENAME_FAILED"
  | "RENAME_HELPER_MISSING";

export interface LauncherError {
  code: ErrorCode;
}

export type StateName =
  | "Starting"
  | "NotInstalled"
  | "Welcome"
  | "Register"
  | "Reset"
  | "LoggingIn"
  | "Connecting"
  | "Pending"
  | "Blocked"
  | "Connected"
  | "Error";

export type Tone = "ok" | "warning" | "error" | "neutral";

export interface Snapshot {
  state: StateName;
  notice: null | "session_expired" | "login_incomplete" | "password_changed" | "disconnected";
  login_url: string | null;
  email: string | null;
  connected: { ip: string; name: string; peers_online: number } | null;
  error: LauncherError | null;
  approve_menu: boolean;
  account: Account | null;
  status_bar: { tone: Tone; text: string };
}

export type DriveKind = "share" | "release" | "tool";
export type DriveState = "connected" | "connecting" | "waiting" | "error";

export interface DriveStatus {
  kind: DriveKind;
  letter: string;
  state: DriveState;
  error: { code: ErrorCode; win32: number | null } | null;
}

// null on Fedora: every drive element is hidden (specs/004-network-drives FR-040).
export interface DrivesSnapshot {
  drives: DriveStatus[];
  server: { host: string; ip: string } | null;
  busy: boolean;
}

export type ToolKind = "python" | "exe" | "bat";

export interface ToolCard {
  id: string;
  name: string;
  description: string;
  icon: string | null;
  kind: ToolKind;
  console: boolean;
}

// specs/005-tool-panel-runner/contracts/tauri-ipc.md; supported = false on Fedora.
export interface ToolsView {
  supported: boolean;
  drive_ready: boolean;
  ui: { title: string; accent: string; announcement: string };
  features: { send_file: boolean; rename_desktop: boolean; approve_pending: boolean };
  categories: { id: string; name: string; tools: ToolCard[] }[];
  pinned: ToolCard[];
  config_error: { lines: number[]; unsupported_schema: boolean } | null;
  running: string[];
}

export type RunState = "starting" | "running" | "succeeded" | "failed" | "stopped" | "start_failed";

export interface RunView {
  id: number;
  tool_id: string;
  tool_name: string;
  console: boolean;
  state: RunState;
  exit_code: number | null;
  stderr_tail: string[];
  error_seen: boolean;
  error: { code: ErrorCode; win32: number | null } | null;
  started_at: string;
  ended_at: string | null;
}

export interface ToolRef {
  id: string;
  run_id: number;
}

export interface LogLine {
  stream: "out" | "err";
  text: string;
}

export type RunEvent =
  | { kind: "started"; run: RunView }
  | { kind: "lines"; run_id: number; lines: LogLine[] }
  | { kind: "ended"; run: RunView };

// specs/006-p2p-file-transfer/data-model.md
export interface PeerEntry {
  peer_id: string;
  peer_name: string;
  user_id: string;
  user_name: string;
  email: string;
  ip: string;
  receiving: boolean;
}

export interface UserEntry {
  user_id: string;
  name: string;
  email: string;
}

export interface DirectoryView {
  peers: PeerEntry[];
  others: UserEntry[];
  share_ready: boolean;
}

export type TransferState =
  | "Preparing"
  | "WaitingAccept"
  | "Sending"
  | "Receiving"
  | "Reconnecting"
  | "Copying"
  | "Done"
  | "Declined"
  | "TimedOut"
  | "Cancelled"
  | "Interrupted"
  | "Failed";

export type FileState = "Pending" | "Transferring" | "Done" | "Failed";

export interface FileView {
  name: string;
  size: number;
  done: number;
  state: FileState;
  error: LauncherError | null;
  saved_as: string | null;
}

export interface TransferView {
  id: string;
  direction: "Send" | "Receive";
  via: "Direct" | "Inbox";
  user_name: string;
  peer_name: string;
  state: TransferState;
  error: LauncherError | null;
  files: FileView[];
  total: number;
  done: number;
  rate: number;
  eta: number | null;
  folder: string | null;
}

export interface OfferView {
  id: number;
  user_name: string;
  peer_name: string;
  files: { name: string; size: number }[];
  total: number;
  remaining: number;
  resume: boolean;
  deadline: number;
}

export interface InboxView {
  by_sender: { name: string; files: number; bytes: number; batches: string[] }[];
  hidden: boolean;
}

// supported = false on Fedora: every send-file element is hidden.
// specs/008 data-model.md §UpdateView
export type UpdatePhase =
  | "idle"
  | "checking"
  | "up_to_date"
  | "available"
  | "downloading"
  | "ready"
  | "installing"
  | "error";

export interface UpdateView {
  current: string;
  phase: UpdatePhase;
  available: { version: string; notes: string; required: boolean } | null;
  prompt: boolean;
  progress: { received: number; total: number } | null;
  error: LauncherError | null;
  disk_needed: number | null;
  fedora_url: string | null;
  just_updated: string | null;
  checked_at: string | null;
}

export interface UpdateBlockers {
  transfers: string[];
  tools: string[];
}

export interface TransfersView {
  supported: boolean;
  receiving: boolean;
  receive_dir: string;
  invite: boolean;
  offers: OfferView[];
  active: TransferView[];
  inbox: InboxView;
}

export type HistoryStatus = "Done" | "Declined" | "TimedOut" | "Interrupted" | "Failed" | "Cancelled" | "Inbox";

export interface HistoryEntry {
  id: string;
  direction: "Send" | "Receive";
  via: "Direct" | "Inbox";
  peer_name: string;
  files: { name: string; size: number; saved_as: string | null }[];
  total: number;
  at: number;
  status: HistoryStatus;
  error: LauncherError | null;
  folder: string | null;
}

export interface Picked {
  files: { path: string; name: string; size: number }[];
  folders: string[];
}

export interface Invite {
  email: string;
  name: string;
  invited_by: string;
  expires_at: string;
}

// specs/007-rename-device/data-model.md §NameReport
export type NameRule =
  | { kind: "not_empty" }
  | { kind: "max_len"; n: number }
  | { kind: "allowed_chars" }
  | { kind: "no_edge_dash" }
  | { kind: "not_all_digits" }
  | { kind: "changed" };

export interface NameReport {
  ok: boolean;
  rules: { rule: NameRule; met: boolean }[];
  suggestion: string | null;
}

export type RenameTarget = "network" | "host";

export type RenameBlocked = "NotConnected" | "DomainJoined";

export interface RenameView {
  network: { current: string | null; blocked: RenameBlocked | null; unsynced: string | null };
  host: { platform: "Windows" | "Linux"; current: string; pending: string | null; blocked: RenameBlocked | null };
}

export type NetworkSync = { kind: "Synced"; value: string } | { kind: "Skipped" } | { kind: "Failed"; value: LauncherError };

export interface HostRenameOutcome {
  name: string;
  needs_restart: boolean;
  network: NetworkSync;
}

export interface RenameDiag {
  host: boolean;
  name: string;
}

export interface PolicyReport {
  min_len: boolean;
  upper: boolean;
  digit: boolean;
  special: boolean;
  matches: boolean;
  max_len: boolean;
  no_control: boolean;
}

export type Idp = "google" | "local" | "other";

export interface PendingAccount {
  id: string;
  name: string;
  email: string;
  idp: Idp;
  registered_at_estimate: string;
}

export type ApproveOrigin = "auto" | "menu";

export interface Account {
  email: string;
  name: string;
  idp: Idp;
  role: string;
  can_reset: boolean;
  peer_name: string;
}

export interface ResetOptions {
  mode: "online" | "key" | "none";
  accounts: string[];
  blocked_reason: null | "google" | "admin";
}

export function errorCode(e: unknown): ErrorCode {
  if (e && typeof e === "object" && "code" in e) return (e as LauncherError).code;
  return "SERVER_ERROR";
}

export type Motion = "system" | "on" | "off";

export type Theme = "system" | "light" | "dark";

export type Mode = "glass" | "flat" | "classic";
export type Appearance = { mode: Mode; blur: number; wallpaper: string; motion: Motion; theme: Theme };

export type AppearanceCaps = { transparent_backdrop: boolean; transparency_effects: boolean };

export const ipc = {
  onState: (cb: (s: Snapshot) => void): Promise<UnlistenFn> =>
    listen<Snapshot>("state-changed", (e) => cb(e.payload)),
  onDrives: (cb: (s: DrivesSnapshot | null) => void): Promise<UnlistenFn> =>
    listen<DrivesSnapshot | null>("drives-changed", (e) => cb(e.payload)),
  onTools: (cb: (v: ToolsView) => void): Promise<UnlistenFn> =>
    listen<ToolsView>("tools-changed", (e) => cb(e.payload)),
  onRun: (cb: (e: RunEvent) => void): Promise<UnlistenFn> => listen<RunEvent>("tool-run", (e) => cb(e.payload)),
  appReady: () => invoke<void>("app_ready"),
  appQuit: () => invoke<void>("app_quit"),
  backgroundGet: () => invoke<boolean>("background_get"),
  backgroundSet: (enabled: boolean) => invoke<void>("background_set", { enabled }),
  pinsGet: () => invoke<string[] | null>("pins_get"),
  pinsSet: (ids: string[] | null) => invoke<void>("pins_set", { ids }),
  appearanceGet: () => invoke<Appearance>("appearance_get"),
  appearanceSet: (appearance: Appearance) => invoke<void>("appearance_set", { appearance }),
  appearanceCaps: () => invoke<AppearanceCaps>("appearance_caps"),
  loginStart: () => invoke<void>("login_start"),
  disconnect: () => invoke<void>("disconnect"),
  loginReopenBrowser: () => invoke<void>("login_reopen_browser"),
  registerOpen: () => invoke<void>("register_open"),
  registerCancel: () => invoke<void>("register_cancel"),
  inviteLookup: (input: string) => invoke<Invite>("invite_lookup", { input }),
  passwordCheck: (password: string, confirm: string) =>
    invoke<PolicyReport>("password_check", { password, confirm }),
  renameCheck: (kind: RenameTarget, name: string, current?: string) =>
    invoke<NameReport>("rename_check", { kind, name, current: current ?? null }),
  renameView: () => invoke<RenameView>("rename_view"),
  renameNetwork: (name: string) => invoke<{ name: string }>("rename_network", { name }),
  renameHost: (name: string) => invoke<HostRenameOutcome>("rename_host", { name }),
  renameRestart: () => invoke<void>("rename_restart"),
  inviteAccept: (input: string, password: string, confirm: string) =>
    invoke<{ email: string }>("invite_accept", { input, password, confirm }),
  pendingList: () => invoke<PendingAccount[]>("pending_list"),
  pendingApprove: (userId: string, origin: ApproveOrigin) =>
    invoke<void>("pending_approve", { userId, origin }),
  resetOpen: () => invoke<void>("reset_open"),
  resetCancel: () => invoke<void>("reset_cancel"),
  resetOptions: () => invoke<ResetOptions>("reset_options"),
  passwordReset: (email: string | null, password: string, confirm: string) =>
    invoke<void>("password_reset", { email, password, confirm }),
  retry: () => invoke<void>("retry"),
  diagnosticsCopy: (
    code: string,
    drive: DriveKind | null = null,
    tool: ToolRef | null = null,
    toolConfig = false,
    transfer: string | null = null,
    update = false,
    rename: RenameDiag | null = null,
  ) =>
    invoke<void>("diagnostics_copy", {
      code,
      drive,
      tool,
      toolConfig: toolConfig || null,
      transfer,
      update: update || null,
      rename,
    }),
  drivesClearConflict: () => invoke<void>("drives_clear_conflict"),
  drivesReconnect: (kind: DriveKind | null) => invoke<void>("drives_reconnect", { kind }),
  drivesFreeLetters: () => invoke<string[]>("drives_free_letters"),
  drivesChangeLetter: (kind: DriveKind, letter: string) => invoke<void>("drives_change_letter", { kind, letter }),
  drivesOpen: (kind: DriveKind) => invoke<void>("drives_open", { kind }),
  toolsGet: () => invoke<ToolsView>("tools_get"),
  toolsRefresh: () => invoke<void>("tools_refresh"),
  toolRun: (id: string) => invoke<number>("tool_run", { id }),
  toolIcon: (id: string) => invoke<ArrayBuffer>("tool_icon", { id }),
  toolStop: (runId: number) => invoke<void>("tool_stop", { runId }),
  toolRuns: () => invoke<RunView[]>("tool_runs"),
  runLog: (runId: number) => invoke<LogLine[]>("run_log", { runId }),
  runClose: (runId: number) => invoke<void>("run_close", { runId }),
  runSeen: (runId: number) => invoke<void>("run_seen", { runId }),
  onTransfers: (cb: (v: TransfersView) => void): Promise<UnlistenFn> =>
    listen<TransfersView>("transfers-changed", (e) => cb(e.payload)),
  transfersGet: () => invoke<TransfersView>("transfers_get"),
  receiveSet: (on: boolean) => invoke<void>("receive_set", { on }),
  receiveDirSet: (path: string | null) => invoke<void>("receive_dir_set", { path }),
  receiveInviteDismiss: () => invoke<void>("receive_invite_dismiss"),
  transferDirectory: () => invoke<DirectoryView>("transfer_directory"),
  transferSend: (peerId: string, paths: string[]) => invoke<string>("transfer_send", { peerId, paths }),
  transferSendInbox: (userId: string, paths: string[]) => invoke<string>("transfer_send_inbox", { userId, paths }),
  transferToInbox: (transferId: string) => invoke<string>("transfer_to_inbox", { transferId }),
  inboxSave: (batchIds: string[]) => invoke<string>("inbox_save", { batchIds }),
  inboxSkip: () => invoke<void>("inbox_skip"),
  transferResume: (transferId: string) => invoke<void>("transfer_resume", { transferId }),
  transferRetryFile: (transferId: string, index: number) =>
    invoke<string>("transfer_retry_file", { transferId, index }),
  transferCancel: (transferId: string) => invoke<void>("transfer_cancel", { transferId }),
  transferDismiss: (transferId: string) => invoke<void>("transfer_dismiss", { transferId }),
  transferHistory: () => invoke<HistoryEntry[]>("transfer_history"),
  offerAnswer: (offerId: number, accept: boolean) => invoke<void>("offer_answer", { offerId, accept }),
  pathsInspect: (paths: string[]) => invoke<Picked>("paths_inspect", { paths }),
  filesPick: () => invoke<Picked>("files_pick"),
  folderPick: () => invoke<string | null>("folder_pick"),
  revealPath: (path: string) => invoke<void>("reveal_path", { path }),
  onUpdate: (cb: (v: UpdateView) => void): Promise<UnlistenFn> =>
    listen<UpdateView>("update-changed", (e) => cb(e.payload)),
  updateGet: () => invoke<UpdateView>("update_get"),
  updateCheck: () => invoke<UpdateView>("update_check"),
  updateInstall: () => invoke<void>("update_install"),
  updateSeen: () => invoke<void>("update_seen"),
  updateBlockers: () => invoke<UpdateBlockers>("update_blockers"),
  updateOpenDownload: () => invoke<void>("update_open_download"),
  downloadPageOpen: () => invoke<void>("download_page_open"),
};
