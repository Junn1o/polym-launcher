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
