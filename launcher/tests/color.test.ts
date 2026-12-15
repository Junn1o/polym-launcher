import { describe, expect, it } from "vitest";
import { onAccent } from "../src/lib/color";

describe("onAccent", () => {
  it("keeps white on the default blue", () => {
    expect(onAccent("#2F6FED")).toBe("#ffffff");
  });

  it("switches to dark text on a light accent", () => {
    expect(onAccent("#FFD43B")).toBe("#111418");
    expect(onAccent("#fe0")).toBe("#111418");
  });

  it("falls back to white for a malformed value", () => {
    expect(onAccent("blue")).toBe("#ffffff");
  });
});
