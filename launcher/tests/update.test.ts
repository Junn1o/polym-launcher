import { describe, expect, it } from "vitest";
import { UPDATE_TEXT, blockerItems, diskText, mb, notesText, progressText } from "../src/lib/update";

describe("update texts", () => {
  it("uses the contract sentences", () => {
    expect(UPDATE_TEXT.available("1.3.0")).toBe("Có bản mới 1.3.0");
    expect(UPDATE_TEXT.updated("1.3.0")).toBe("Đã cập nhật lên 1.3.0");
    expect(UPDATE_TEXT.latest("1.3.0")).toBe("Bạn đang dùng bản mới nhất (1.3.0)");
    expect(UPDATE_TEXT.required).toBe("Cần cập nhật để tiếp tục sử dụng");
  });

  it("shows a placeholder for empty notes and keeps line breaks", () => {
    expect(notesText("")).toBe("Không có ghi chú");
    expect(notesText("  \n ")).toBe("Không có ghi chú");
    expect(notesText("Dòng 1\nDòng 2")).toBe("Dòng 1\nDòng 2");
  });

  it("formats sizes in MB with a comma", () => {
    expect(mb(5 * 1048576)).toBe("5,0 MB");
    expect(progressText(1572864, 5452595)).toBe("Đang tải… 1,5 MB / 5,2 MB");
    expect(diskText(57671680)).toBe("Không đủ chỗ trống để tải bản cập nhật (cần 55,0 MB)");
  });

  it("lists transfers before tools", () => {
    expect(blockerItems({ transfers: ["Gửi file cho An"], tools: ["Xuất báo cáo"] })).toEqual([
      "Gửi file cho An",
      "Công cụ Xuất báo cáo",
    ]);
    expect(blockerItems({ transfers: [], tools: [] })).toEqual([]);
  });
});
