import { describe, expect, it } from "vitest";
import { formatLocal } from "../src/lib/time";

describe("formatLocal", () => {
  it("formats in local time", () => {
    const iso = "2026-12-09T10:05:00Z";
    const d = new Date(iso);
    const want = `${String(d.getDate()).padStart(2, "0")}/12/2026 ${String(d.getHours()).padStart(2, "0")}:05`;
    expect(formatLocal(iso)).toBe(want);
  });

  it("returns the input when it is not a date", () => {
    expect(formatLocal("không phải ngày")).toBe("không phải ngày");
  });
});

import { relativeVi } from "../src/lib/time";

describe("relativeVi", () => {
  const now = new Date("2026-12-06T07:00:00Z");
  it("formats minutes, hours and days", () => {
    expect(relativeVi("2026-12-06T06:59:30Z", now)).toBe("tạo vừa xong");
    expect(relativeVi("2026-12-06T06:57:00Z", now)).toBe("tạo 3 phút trước");
    expect(relativeVi("2026-12-06T05:00:00Z", now)).toBe("tạo 2 giờ trước");
    expect(relativeVi("2026-12-04T07:00:00Z", now)).toBe("tạo 2 ngày trước");
  });
  it("is empty for bad input", () => {
    expect(relativeVi("x", now)).toBe("");
  });
});
