import type { navItems, PageId } from "./nav";

// What the classic title bar, menu bar and taskbar show; Home fills in the pages once connected.
export const screen = $state<{
  name: string;
  page: PageId | null;
  items: ReturnType<typeof navItems>;
  go: ((id: PageId) => void) | null;
  refresh: (() => void) | null;
}>({ name: "", page: null, items: [], go: null, refresh: null });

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
