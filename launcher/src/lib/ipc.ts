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
  | "BUSY";

export interface LauncherError {
  code: ErrorCode;
}

export type StateName =
  | "Starting"
  | "NotInstalled"
  | "Welcome"
  | "Register"
  | "LoggingIn"
  | "Connecting"
  | "Pending"
  | "Blocked"
  | "Connected"
  | "Error";

export type Tone = "ok" | "warning" | "error" | "neutral";

export interface Snapshot {
  state: StateName;
  notice: null | "session_expired" | "login_incomplete";
  login_url: string | null;
  email: string | null;
  connected: { ip: string; name: string; peers_online: number } | null;
  error: LauncherError | null;
  approve_menu: boolean;
  status_bar: { tone: Tone; text: string };
}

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

export function errorCode(e: unknown): ErrorCode {
  if (e && typeof e === "object" && "code" in e) return (e as LauncherError).code;
  return "SERVER_ERROR";
}

export const ipc = {
  onState: (cb: (s: Snapshot) => void): Promise<UnlistenFn> =>
    listen<Snapshot>("state-changed", (e) => cb(e.payload)),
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
  retry: () => invoke<void>("retry"),
  diagnosticsCopy: (code: string) => invoke<void>("diagnostics_copy", { code }),
};
