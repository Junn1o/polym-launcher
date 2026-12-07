import type { ErrorCode } from "./ipc";

export type PrimaryAction = "retry" | "copy" | "login";

export interface ErrorMessage {
  text: string;
  primary: PrimaryAction;
  retry: string;
}

// contracts/ui-screens.md §Câu lỗi theo mã. Every user-facing error carries a retry action (constitution VIII).
export const ERRORS: Record<Exclude<ErrorCode, "APPROVE_NOT_PENDING" | "BUSY">, ErrorMessage> = {
  NOT_INVITE: { text: "Đây không phải link mời", primary: "retry", retry: "Xoá ô nhập, đặt con trỏ vào ô" },
  INVITE_EXPIRED: {
    text: "Link mời đã hết hạn. Hãy xin admin gửi link mới",
    primary: "copy",
    retry: "Tra lại mã",
  },
  INVITE_INVALID: {
    text: "Link mời không hợp lệ hoặc đã được dùng. Hãy kiểm tra lại hoặc xin admin link mới",
    primary: "retry",
    retry: "Xoá ô nhập để dán lại",
  },
  EMAIL_TAKEN: {
    text: "Email này đã có tài khoản. Hãy dùng Đăng nhập",
    primary: "login",
    retry: "Gửi lại yêu cầu tạo tài khoản",
  },
  WEAK_PASSWORD: {
    text: "Mật khẩu chưa đạt yêu cầu của máy chủ. Hãy đổi mật khẩu khác",
    primary: "retry",
    retry: "Đưa con trỏ về ô mật khẩu",
  },
  NO_NETWORK: {
    text: "Không kết nối được tới máy chủ. Hãy kiểm tra mạng Internet",
    primary: "retry",
    retry: "Lặp lại thao tác lỗi",
  },
  SERVER_ERROR: { text: "Máy chủ đang gặp lỗi. Hãy thử lại sau ít phút", primary: "retry", retry: "Lặp lại thao tác lỗi" },
  UPSTREAM_UNAVAILABLE: { text: "Máy chủ đang bận. Hãy thử lại sau ít phút", primary: "retry", retry: "Lặp lại thao tác lỗi" },
  NETBIRD_NOT_INSTALLED: {
    text: "Máy chưa cài NetBird. Hãy liên hệ admin",
    primary: "copy",
    retry: "Kiểm tra lại từ đầu",
  },
  NETBIRD_CLI_FAILED: { text: "Không chạy được NetBird trên máy này", primary: "retry", retry: "Kiểm tra lại từ đầu" },
  LOGIN_TIMEOUT: { text: "Quá 5 phút mà chưa đăng nhập xong", primary: "retry", retry: "Chạy lại đăng nhập" },
  LOGIN_FAILED: {
    text: "Đăng nhập không thành công. Hãy kiểm tra email và mật khẩu",
    primary: "retry",
    retry: "Chạy lại đăng nhập",
  },
  ACCOUNT_BLOCKED: {
    text: "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin",
    primary: "copy",
    retry: "Kiểm tra lại từ đầu",
  },
  ONBOARD_UNREACHABLE: {
    text: "Không kiểm tra được trạng thái tài khoản",
    primary: "retry",
    retry: "Hỏi lại danh sách chờ duyệt",
  },
  APPROVE_NOT_FOUND: {
    text: "Không tìm thấy tài khoản này. Có thể tài khoản đã bị xoá",
    primary: "retry",
    retry: "Làm mới danh sách",
  },
  APPROVED_STILL_PENDING: { text: "Đã duyệt nhưng chưa vào được mạng", primary: "retry", retry: "Chạy lại đăng nhập" },
};

export const NOT_PENDING_TEXT = "Tài khoản này đã được duyệt";

export function messageFor(code: ErrorCode): ErrorMessage | null {
  if (code === "APPROVE_NOT_PENDING" || code === "BUSY") return null;
  return ERRORS[code];
}
