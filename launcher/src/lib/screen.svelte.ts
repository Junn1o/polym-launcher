import type { navItems, PageId } from "./nav";

// What the classic title bar, menu bar and taskbar show; Home fills in the pages once connected.
export const screen = $state<{
  name: string;
  page: PageId | null;
  items: ReturnType<typeof navItems>;
  go: ((id: PageId) => void) | null;
  refresh: (() => void) | null;
  // Pages with a taskbar button in the classic look, in opening order; "home" is always first (FR-005a).
  open: PageId[];
  close: ((id: PageId) => void) | null;
}>({ name: "", page: null, items: [], go: null, refresh: null, open: [], close: null });

// Adds the page shown, drops pages that are gone; home stays first whatever happens.
export function syncOpen(open: PageId[], page: PageId, available: (id: PageId) => boolean): PageId[] {
  const kept = open.filter((id) => id !== "home" && available(id));
  if (page !== "home" && !kept.includes(page)) kept.push(page);
  return ["home", ...kept];
}

// Closing the page on show moves to the one opened just before it.
export function closeOpen(open: PageId[], page: PageId, id: PageId): { open: PageId[]; page: PageId } {
  if (id === "home") return { open, page };
  const at = open.indexOf(id);
  const next = open.filter((x) => x !== id);
  return { open: next, page: page === id ? (next[Math.max(0, at - 1)] ?? "home") : page };
}

export const OUTER_NAMES: Record<string, string> = {
  Starting: "Đang kiểm tra",
  NotInstalled: "Chưa cài NetBird",
  Welcome: "Chào bạn",
  Register: "Đăng ký",
  Reset: "Đặt lại mật khẩu",
  LoggingIn: "Đăng nhập",
  Connecting: "Đang kết nối",
  Pending: "Duyệt tài khoản",
  Blocked: "Tài khoản bị khoá",
  Error: "Có lỗi",
  UpdateRequired: "Cần cập nhật",
};
