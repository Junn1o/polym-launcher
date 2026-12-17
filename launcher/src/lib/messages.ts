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
    text: "Máy chưa cài NetBird. Hãy tải và cài NetBird rồi bấm Thử lại",
    primary: "retry",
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
  // specs/006-p2p-file-transfer/contracts/ui-screens.md "Câu thông báo"; {N} is the other person, {F} a file name.
  P2P_UNREACHABLE: {
    text: "Không gửi trực tiếp được cho {N}. Bạn có thể gửi vào hộp thư.",
    primary: "retry",
    retry: "Gửi lại",
  },
  P2P_NOT_RECEIVING: {
    text: "Không gửi trực tiếp được cho {N}. Bạn có thể gửi vào hộp thư.",
    primary: "retry",
    retry: "Gửi lại",
  },
  P2P_DECLINED: { text: "{N} đã từ chối", primary: "retry", retry: "Gửi lại" },
  P2P_TIMEOUT: { text: "{N} không phản hồi", primary: "retry", retry: "Gửi lại" },
  P2P_NO_SPACE: { text: "Máy của {N} không đủ chỗ trống", primary: "retry", retry: "Gửi lại" },
  P2P_HASH_MISMATCH: { text: "File {F} bị lỗi khi truyền", primary: "retry", retry: "Gửi lại file này" },
  P2P_INTERRUPTED: { text: "Gửi bị gián đoạn", primary: "retry", retry: "Gửi tiếp" },
  P2P_FILE_CHANGED: { text: "File {F} bị thay đổi trong lúc gửi", primary: "retry", retry: "Gửi lại file này" },
  P2P_FILE_READ: {
    text: "Không đọc được file {F}. File có thể đang mở trong chương trình khác.",
    primary: "retry",
    retry: "Gửi lại file này",
  },
  P2P_PORT_BUSY: {
    text: "Không bật được Nhận file vì một chương trình khác đang dùng cổng nhận.",
    primary: "copy",
    retry: "Thử lại",
  },
  P2P_OLD_VERSION: { text: "Máy của {N} cần cập nhật Polym", primary: "copy", retry: "Gửi lại" },
  P2P_BUSY: {
    text: "Máy của {N} đang có nhiều lời mời gửi. Thử lại sau ít phút.",
    primary: "retry",
    retry: "Gửi lại",
  },
  INBOX_NOT_READY: { text: "Ổ chung chưa sẵn sàng", primary: "retry", retry: "Thử lại" },
  INBOX_WRITE: { text: "Không chép được vào hộp thư. Ổ chung có thể đã đầy.", primary: "retry", retry: "Thử lại" },
  INBOX_HASH_MISMATCH: {
    text: "File {F} trong hộp thư bị lỗi; file vẫn được giữ lại",
    primary: "retry",
    retry: "Lưu lại",
  },
  FILE_GONE: { text: "File không còn ở vị trí cũ", primary: "retry", retry: "Thử lại" },
  UPDATE_DOWNLOAD: {
    text: "Không tải được bản cập nhật. Kiểm tra kết nối rồi thử lại.",
    primary: "retry",
    retry: "Thử lại",
  },
  UPDATE_DISK_FULL: {
    text: "Không đủ chỗ trống để tải bản cập nhật",
    primary: "retry",
    retry: "Thử lại",
  },
  UPDATE_SIGNATURE: { text: "Gói cập nhật không hợp lệ. Hãy báo admin.", primary: "copy", retry: "Thử lại" },
  UPDATE_INSTALL: { text: "Không cài được bản cập nhật.", primary: "retry", retry: "Thử lại" },
  UPDATE_REQUIRED: { text: "Cần cập nhật để tiếp tục sử dụng.", primary: "retry", retry: "Cập nhật" },
  // specs/007-rename-device/contracts/ui-screens.md §Lỗi
  NAME_TAKEN: { text: "Tên này đã có máy khác dùng. Hãy chọn tên khác", primary: "retry", retry: "Chọn tên khác" },
  RENAME_CANCELLED: {
    text: "Chưa đổi tên máy vì không được cấp quyền quản trị",
    primary: "retry",
    retry: "Thử lại",
  },
  RENAME_ELEVATION_BLOCKED: {
    text: "Không thể yêu cầu quyền quản trị trên máy này",
    primary: "retry",
    retry: "Thử lại",
  },
  RENAME_DOMAIN_JOINED: {
    text: "Máy này do bộ phận IT quản lý tên. Hãy liên hệ IT",
    primary: "copy",
    retry: "Thử lại",
  },
  RENAME_FAILED: {
    text: "Chưa đổi được tên máy. Hãy thử lại hoặc gửi thông tin cho admin",
    primary: "retry",
    retry: "Thử lại",
  },
  RENAME_HELPER_MISSING: { text: "Thiếu thành phần đổi tên máy. Hãy cài lại Polym", primary: "copy", retry: "Thử lại" },
};

export const NOT_PENDING_TEXT = "Tài khoản này đã được duyệt";

export function messageFor(
  code: ErrorCode,
  letter?: string,
  tool?: string,
  who?: { name?: string; file?: string },
): ErrorMessage | null {
  if (code === "APPROVE_NOT_PENDING" || code === "BUSY") return null;
  const m = ERRORS[code];
  let text = m.text;
  if (letter) text = text.replaceAll("{L}", letter);
  if (tool) text = text.replaceAll("{T}", tool);
  text = text.replaceAll("{N}", who?.name || "người nhận").replaceAll("{F}", who?.file || "");
  return { ...m, text: text.replace(/\s+/g, " ") };
}
