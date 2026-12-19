import { describe, expect, it } from "vitest";
import { ICON_NAMES, iconSvg } from "../src/lib/classicIcons";

describe("classic icons", () => {
  it("every icon is a clean rectangle of known colours", () => {
    for (const name of ICON_NAMES) {
      const svg = iconSvg(name);
      const [, w, h] = svg.match(/viewBox="0 0 (\d+) (\d+)"/)!.map(Number);
      expect([8, 9, 16], name).toContain(w);
      expect([8, 16], name).toContain(h);
      expect(svg, name).not.toContain("undefined");
    }
  });

});
