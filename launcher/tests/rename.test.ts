import { describe, expect, it } from "vitest";
import { ERRORS } from "../src/lib/messages";

// specs/007-rename-device/contracts/ui-screens.md §Lỗi: "Thử lại" only where the table says so.
describe("rename errors", () => {
  const table = [
    ["NAME_TAKEN", "Tên này đã có máy khác dùng. Hãy chọn tên khác", false],
    ["RENAME_CANCELLED", "Chưa đổi tên máy vì không được cấp quyền quản trị", true],
    ["RENAME_ELEVATION_BLOCKED", "Không thể yêu cầu quyền quản trị trên máy này", true],
    ["RENAME_DOMAIN_JOINED", "Máy này do bộ phận IT quản lý tên. Hãy liên hệ IT", false],
    ["RENAME_FAILED", "Chưa đổi được tên máy. Hãy thử lại hoặc gửi thông tin cho admin", true],
    ["RENAME_HELPER_MISSING", "Thiếu thành phần đổi tên máy. Hãy cài lại Polym", false],
  ] as const;

  it.each(table)("%s", (code, text, retry) => {
    expect(ERRORS[code].text).toBe(text);
    expect(ERRORS[code].primary === "retry" && ERRORS[code].retry === "Thử lại").toBe(retry);
  });
});