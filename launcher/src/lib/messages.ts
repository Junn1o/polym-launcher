import type { ErrorCode } from "./ipc";

export type PrimaryAction = "retry" | "copy" | "login";

export interface ErrorMessage {
  text: string;
  primary: PrimaryAction;
  retry: string;
}

export const ADMIN_TEXT =
  "Tài khoản quản trị không tự đặt lại qua launcher. Hãy đổi mật khẩu trên trang quản trị NetBird (mục Change Password), hoặc nhờ người quản trị server.";
export const GOOGLE_TEXT = "Mật khẩu do Google quản lý. Hãy đổi mật khẩu trong tài khoản Google của bạn";
export const WEAK_ON_SERVER_TEXT = "Mật khẩu chưa đủ mạnh theo máy chủ";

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
  INVALID_KEY: {
    text: "Máy này không còn quyền tự đặt lại mật khẩu. Hãy liên hệ admin",
    primary: "copy",
    retry: "Kiểm tra lại khoá của máy",
  },
  ADMIN_RESET_FORBIDDEN: { text: ADMIN_TEXT, primary: "retry", retry: "Gửi lại" },
  NOT_LOCAL_USER: {
    text: "Tài khoản này không đăng nhập bằng email và mật khẩu, nên không đặt lại được ở đây",
    primary: "copy",
    retry: "Gửi lại",
  },
  NO_RECOVERY_KEY: {
    text: "Không thể tự đặt lại trên máy này. Hãy liên hệ admin",
    primary: "copy",
    retry: "Kiểm tra lại khoá của máy",
  },
  // specs/004-network-drives/contracts/ui-screens.md "Câu lỗi"; {L} is the drive letter.
  SMB_UNREACHABLE: {
    text: "Không tới được máy chủ ổ mạng. Kiểm tra kết nối mạng công ty rồi thử lại",
    primary: "retry",
    retry: "Gắn lại ổ",
  },
  SMB_AUTH: { text: "Máy chủ từ chối đăng nhập ổ mạng. Hãy báo admin", primary: "copy", retry: "Gắn lại ổ" },
  DRIVE_LETTER_TAKEN: { text: "Ký tự {L}: đang được ổ khác dùng", primary: "retry", retry: "Gắn lại ổ" },
  SMB_CONFLICT: { text: "Máy đang có kết nối khác tới máy chủ này", primary: "retry", retry: "Gắn lại ổ" },
  DRIVE_IN_USE: {
    text: "Có file đang mở trên ổ {L}:. Đóng các file đó rồi thử lại",
    primary: "retry",
    retry: "Gắn lại ổ",
  },
  SMB_DENIED: { text: "Máy chủ không cho phép truy cập ổ này. Hãy báo admin", primary: "copy", retry: "Gắn lại ổ" },
  SMB_SECURITY: {
    text: "Máy này chưa đáp ứng yêu cầu bảo mật của ổ mạng. Hãy báo admin",
    primary: "copy",
    retry: "Gắn lại ổ",
  },
  SMB_OTHER: { text: "Không gắn được ổ mạng. Hãy thử lại hoặc báo admin", primary: "retry", retry: "Gắn lại ổ" },
  DRIVE_ELEVATED: {
    text: "Launcher đang chạy bằng quyền quản trị nên ổ sẽ không hiện trong Explorer. Hãy đóng và mở lại launcher bình thường",
    primary: "copy",
    retry: "Kiểm tra lại",
  },
  // specs/005-tool-panel-runner/contracts/ui-screens.md
  TOOL_DRIVE_NOT_READY: {
    text: "Ổ công cụ chưa sẵn sàng. Chờ kết nối mạng công ty rồi thử lại.",
    primary: "retry",
    retry: "Chạy lại",
  },
  TOOL_RUNTIME_MISSING: { text: "Thiếu môi trường chạy cho công cụ này. Hãy báo admin.", primary: "copy", retry: "Chạy lại" },
  TOOL_ENTRY_MISSING: { text: "Không tìm thấy file của công cụ. Hãy báo admin.", primary: "copy", retry: "Chạy lại" },
  TOOL_START_FAILED: {
    text: "Không mở được công cụ. Thử lại, nếu vẫn lỗi hãy báo admin.",
    primary: "retry",
    retry: "Chạy lại",
  },
  TOOL_FAILED: { text: "{T} gặp lỗi.", primary: "retry", retry: "Chạy lại" },
};

export const NOT_PENDING_TEXT = "Tài khoản này đã được duyệt";

export function messageFor(code: ErrorCode, letter?: string, tool?: string): ErrorMessage | null {
  if (code === "APPROVE_NOT_PENDING" || code === "BUSY") return null;
  const m = ERRORS[code];
  let text = m.text;
  if (letter) text = text.replaceAll("{L}", letter);
  if (tool) text = text.replaceAll("{T}", tool);
  return { ...m, text };
}
