import { describe, expect, it } from "vitest";
import { ERRORS, messageFor } from "../src/lib/messages";
import type { ErrorCode } from "../src/lib/ipc";

// data-model.md §LauncherError
const ALL: ErrorCode[] = [
  "NOT_INVITE", "INVITE_EXPIRED", "INVITE_INVALID", "EMAIL_TAKEN", "WEAK_PASSWORD", "NO_NETWORK",
  "SERVER_ERROR", "NETBIRD_NOT_INSTALLED", "NETBIRD_CLI_FAILED", "LOGIN_TIMEOUT", "LOGIN_FAILED",
  "ACCOUNT_BLOCKED", "ONBOARD_UNREACHABLE", "APPROVE_NOT_FOUND", "APPROVE_NOT_PENDING",
  "APPROVED_STILL_PENDING", "UPSTREAM_UNAVAILABLE", "BUSY",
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
});
