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
  | "TOOL_FAILED";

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
  notice: null | "session_expired" | "login_incomplete" | "password_changed";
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

export interface Invite {
  email: string;
  name: string;
  invited_by: string;
  expires_at: string;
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

export const ipc = {
  onState: (cb: (s: Snapshot) => void): Promise<UnlistenFn> =>
    listen<Snapshot>("state-changed", (e) => cb(e.payload)),
  onDrives: (cb: (s: DrivesSnapshot | null) => void): Promise<UnlistenFn> =>
    listen<DrivesSnapshot | null>("drives-changed", (e) => cb(e.payload)),
  onTools: (cb: (v: ToolsView) => void): Promise<UnlistenFn> =>
    listen<ToolsView>("tools-changed", (e) => cb(e.payload)),
  onRun: (cb: (e: RunEvent) => void): Promise<UnlistenFn> => listen<RunEvent>("tool-run", (e) => cb(e.payload)),
  appReady: () => invoke<void>("app_ready"),
  backgroundGet: () => invoke<boolean>("background_get"),
  backgroundSet: (enabled: boolean) => invoke<void>("background_set", { enabled }),
  loginStart: () => invoke<void>("login_start"),
  loginReopenBrowser: () => invoke<void>("login_reopen_browser"),
  registerOpen: () => invoke<void>("register_open"),
  registerCancel: () => invoke<void>("register_cancel"),
  inviteLookup: (input: string) => invoke<Invite>("invite_lookup", { input }),
  passwordCheck: (password: string, confirm: string) =>
    invoke<PolicyReport>("password_check", { password, confirm }),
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
  diagnosticsCopy: (code: string, drive: DriveKind | null = null, tool: ToolRef | null = null, toolConfig = false) =>
    invoke<void>("diagnostics_copy", { code, drive, tool, toolConfig: toolConfig || null }),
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
};
