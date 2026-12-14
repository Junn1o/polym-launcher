import { describe, expect, it } from "vitest";
import { ADMIN_TEXT, ERRORS, GOOGLE_TEXT, messageFor, WEAK_ON_SERVER_TEXT } from "../src/lib/messages";
import type { ErrorCode } from "../src/lib/ipc";

// data-model.md §LauncherError
const ALL: ErrorCode[] = [
  "NOT_INVITE", "INVITE_EXPIRED", "INVITE_INVALID", "EMAIL_TAKEN", "WEAK_PASSWORD", "NO_NETWORK",
  "SERVER_ERROR", "NETBIRD_NOT_INSTALLED", "NETBIRD_CLI_FAILED", "LOGIN_TIMEOUT", "LOGIN_FAILED",
  "ACCOUNT_BLOCKED", "ONBOARD_UNREACHABLE", "APPROVE_NOT_FOUND", "APPROVE_NOT_PENDING",
  "APPROVED_STILL_PENDING", "UPSTREAM_UNAVAILABLE", "BUSY",
  "INVALID_KEY", "ADMIN_RESET_FORBIDDEN", "NOT_LOCAL_USER", "NO_RECOVERY_KEY",
  "SMB_UNREACHABLE", "SMB_AUTH", "DRIVE_LETTER_TAKEN", "SMB_CONFLICT", "DRIVE_IN_USE", "SMB_DENIED",
  "SMB_SECURITY", "SMB_OTHER", "DRIVE_ELEVATED",
  "TOOL_DRIVE_NOT_READY", "TOOL_RUNTIME_MISSING", "TOOL_ENTRY_MISSING", "TOOL_START_FAILED", "TOOL_FAILED",
  "P2P_UNREACHABLE", "P2P_DECLINED", "P2P_TIMEOUT", "P2P_NOT_RECEIVING", "P2P_NO_SPACE", "P2P_HASH_MISMATCH",
  "P2P_INTERRUPTED", "P2P_FILE_CHANGED", "P2P_FILE_READ", "P2P_PORT_BUSY", "P2P_OLD_VERSION", "P2P_BUSY",
  "INBOX_NOT_READY", "INBOX_WRITE", "INBOX_HASH_MISMATCH", "FILE_GONE",
  "UPDATE_DOWNLOAD", "UPDATE_DISK_FULL", "UPDATE_SIGNATURE", "UPDATE_INSTALL", "UPDATE_REQUIRED",
  "NAME_TAKEN", "RENAME_CANCELLED", "RENAME_ELEVATION_BLOCKED", "RENAME_DOMAIN_JOINED", "RENAME_FAILED",
  "RENAME_HELPER_MISSING",
];

describe("messages", () => {
  it("covers every user-facing code with text and a retry action", () => {
    for (const code of ALL) {
      const m = messageFor(code);
      if (code === "APPROVE_NOT_PENDING" || code === "BUSY") {
        expect(m).toBeNull();
        continue;
      }
      expect(m, code).not.toBeNull();
      expect(m!.text.length).toBeGreaterThan(0);
      expect(m!.retry.length).toBeGreaterThan(0);
    }
    expect(Object.keys(ERRORS).length).toBe(ALL.length - 2);
  });

  it("uses the exact contract sentences", () => {
    expect(ERRORS.INVITE_EXPIRED.text).toBe("Link mời đã hết hạn. Hãy xin admin gửi link mới");
    expect(ERRORS.NOT_INVITE.text).toBe("Đây không phải link mời");
    expect(ERRORS.ACCOUNT_BLOCKED.text).toBe("Tài khoản của bạn đã bị khoá. Hãy liên hệ admin");
    expect(ERRORS.EMAIL_TAKEN.primary).toBe("login");
  });

  // specs/003-password-self-service/contracts/ui-screens.md
  it("uses the exact password reset sentences", () => {
    expect(ERRORS.INVALID_KEY.text).toBe("Máy này không còn quyền tự đặt lại mật khẩu. Hãy liên hệ admin");
    expect(ERRORS.INVALID_KEY.primary).toBe("copy");
    expect(ERRORS.NO_RECOVERY_KEY.text).toBe("Không thể tự đặt lại trên máy này. Hãy liên hệ admin");
    expect(ERRORS.NO_RECOVERY_KEY.primary).toBe("copy");
    expect(ERRORS.NOT_LOCAL_USER.text).toBe(
      "Tài khoản này không đăng nhập bằng email và mật khẩu, nên không đặt lại được ở đây",
    );
    expect(ERRORS.ADMIN_RESET_FORBIDDEN.text).toBe(ADMIN_TEXT);
    expect(ADMIN_TEXT).toBe(
      "Tài khoản quản trị không tự đặt lại qua launcher. Hãy đổi mật khẩu trên trang quản trị NetBird (mục Change Password), hoặc nhờ người quản trị server.",
    );
    expect(GOOGLE_TEXT).toBe("Mật khẩu do Google quản lý. Hãy đổi mật khẩu trong tài khoản Google của bạn");
    expect(WEAK_ON_SERVER_TEXT).toBe("Mật khẩu chưa đủ mạnh theo máy chủ");
  });

  // specs/004-network-drives/contracts/ui-screens.md "Câu lỗi"
  it("uses the exact network drive sentences", () => {
    expect(ERRORS.SMB_UNREACHABLE.text).toBe(
      "Không tới được máy chủ ổ mạng. Kiểm tra kết nối mạng công ty rồi thử lại",
    );
    expect(ERRORS.SMB_AUTH.text).toBe("Máy chủ từ chối đăng nhập ổ mạng. Hãy báo admin");
    expect(ERRORS.DRIVE_LETTER_TAKEN.text).toBe("Ký tự {L}: đang được ổ khác dùng");
    expect(ERRORS.SMB_CONFLICT.text).toBe("Máy đang có kết nối khác tới máy chủ này");
    expect(ERRORS.DRIVE_IN_USE.text).toBe("Có file đang mở trên ổ {L}:. Đóng các file đó rồi thử lại");
    expect(ERRORS.SMB_DENIED.text).toBe("Máy chủ không cho phép truy cập ổ này. Hãy báo admin");
    expect(ERRORS.SMB_SECURITY.text).toBe("Máy này chưa đáp ứng yêu cầu bảo mật của ổ mạng. Hãy báo admin");
    expect(ERRORS.DRIVE_ELEVATED.text).toBe(
      "Launcher đang chạy bằng quyền quản trị nên ổ sẽ không hiện trong Explorer. Hãy đóng và mở lại launcher bình thường",
    );
    expect(ERRORS.SMB_OTHER.text).toBe("Không gắn được ổ mạng. Hãy thử lại hoặc báo admin");
  });

  it("fills the drive letter and never shows raw numbers", () => {
    expect(messageFor("DRIVE_LETTER_TAKEN", "T")!.text).toBe("Ký tự T: đang được ổ khác dùng");
    expect(messageFor("DRIVE_IN_USE", "P")!.text).toBe("Có file đang mở trên ổ P:. Đóng các file đó rồi thử lại");
    for (const code of ALL) {
      const m = messageFor(code, "T");
      if (m) expect(m.text, code).not.toMatch(/\d{2,}|\{L\}/);
    }
  });

  // specs/005-tool-panel-runner/contracts/ui-screens.md
  it("uses the exact tool sentences", () => {
    expect(ERRORS.TOOL_RUNTIME_MISSING.text).toBe("Thiếu môi trường chạy cho công cụ này. Hãy báo admin.");
    expect(ERRORS.TOOL_ENTRY_MISSING.text).toBe("Không tìm thấy file của công cụ. Hãy báo admin.");
    expect(messageFor("TOOL_FAILED", undefined, "Resize ảnh")!.text).toBe("Resize ảnh gặp lỗi.");
  });

  // specs/006-p2p-file-transfer/contracts/ui-screens.md
  it("uses the exact send-file sentences", () => {
    const n = { name: "Bình" };
    expect(messageFor("P2P_DECLINED", undefined, undefined, n)!.text).toBe("Bình đã từ chối");
    expect(messageFor("P2P_TIMEOUT", undefined, undefined, n)!.text).toBe("Bình không phản hồi");
    expect(messageFor("P2P_NO_SPACE", undefined, undefined, n)!.text).toBe("Máy của Bình không đủ chỗ trống");
    expect(messageFor("P2P_UNREACHABLE", undefined, undefined, n)!.text).toBe(
      "Không gửi trực tiếp được cho Bình. Bạn có thể gửi vào hộp thư.",
    );
    expect(messageFor("P2P_HASH_MISMATCH", undefined, undefined, { file: "a.xlsx" })!.text).toBe(
      "File a.xlsx bị lỗi khi truyền",
    );
    expect(messageFor("P2P_OLD_VERSION", undefined, undefined, n)!.text).toBe("Máy của Bình cần cập nhật Polym");
    expect(ERRORS.P2P_INTERRUPTED.retry).toBe("Gửi tiếp");
    expect(messageFor("P2P_DECLINED")!.text).toBe("người nhận đã từ chối");
    for (const code of ALL) {
      const m = messageFor(code, "T", "x", { name: "A", file: "f" });
      if (m) expect(m.text, code).not.toMatch(/\{[A-Z]\}/);
    }
  });
});
