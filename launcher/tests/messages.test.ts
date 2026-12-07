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
});
