import { describe, expect, it } from "vitest";
import type { ToolCard } from "../src/lib/ipc";
import { filterTools, fold } from "../src/lib/search";

const tool = (id: string, name: string): ToolCard => ({
  id,
  name,
  description: "",
  icon: null,
  kind: "exe",
  console: false,
});

const CATS = [
  { id: "img", name: "Đồ hoạ", tools: [tool("resize", "Resize ảnh"), tool("crop", "Cắt")] },
  { id: "net", name: "Mạng", tools: [tool("ping", "Ping")] },
];

describe("search", () => {
  it("folds case and Vietnamese marks", () => {
    expect(fold("ẢNH")).toBe("anh");
    expect(fold("Đồ hoạ")).toBe("do hoa");
  });

  it("matches by name without marks or case", () => {
    for (const q of ["resize", "anh", "ẢNH", "RESIZE ẢNH"]) {
      expect(filterTools(CATS, q).map((t) => t.id)).toEqual(["resize"]);
    }
  });

  it("matches đ as d", () => {
    expect(filterTools(CATS, "do").map((t) => t.id)).toEqual(["resize", "crop"]);
  });

  it("a category name returns the whole category", () => {
    expect(filterTools(CATS, "mạng").map((t) => t.id)).toEqual(["ping"]);
  });

  it("an empty query returns every tool", () => {
    expect(filterTools(CATS, "  ")).toHaveLength(3);
  });

  it("filters 200 tools in under 50 ms", () => {
    const many = Array.from({ length: 10 }, (_, c) => ({
      id: `c${c}`,
      name: `Nhóm ${c}`,
      tools: Array.from({ length: 20 }, (_, i) => tool(`t${c}-${i}`, `Công cụ xử lý ảnh số ${c * 20 + i}`)),
    }));
    const start = performance.now();
    filterTools(many, "xu ly anh 199");
    expect(performance.now() - start).toBeLessThan(50);
  });
});
