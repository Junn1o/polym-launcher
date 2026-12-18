import { describe, expect, it } from "vitest";
import { formatBytes, formatEta, formatRate, initials } from "../src/lib/transfers";

describe("transfers", () => {
  it("makes initials from Vietnamese names or the email", () => {
    expect(initials("Nguyễn Văn Bình")).toBe("NB");
    expect(initials("an")).toBe("A");
    expect(initials("", "chi.tran@cty.vn")).toBe("CT");
    expect(initials("Long Hoàng (HT01)")).toBe("LH");
    expect(initials("  ", "")).toBe("?");
    expect(initials("đức anh")).toBe("ĐA");
  });

  it("formats sizes, speed and time left", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1536)).toBe("1,5 KB");
    expect(formatBytes(120 * 1024 * 1024)).toBe("120 MB");
    expect(formatBytes(2 * 1024 ** 3)).toBe("2,0 GB");
    expect(formatRate(10 * 1024 * 1024)).toBe("10,0 MB/s");
    expect(formatEta(null)).toBe("");
    expect(formatEta(30)).toBe("còn dưới 1 phút");
    expect(formatEta(600)).toBe("còn khoảng 10 phút");
    expect(formatEta(3900)).toBe("còn khoảng 1 giờ 5 phút");
  });
});
