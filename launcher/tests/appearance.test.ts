import { beforeAll, describe, expect, it } from "vitest";
import {
  DEFAULT_APPEARANCE,
  FRAME,
  TRANSPARENT_CLEAR,
  TRANSPARENT_PANE_OPACITY,
  decideMode,
  reduceMotion,
  sanitize,
  type Env,
} from "../src/lib/appearance";

const ok: Env = { webgl: true, forcedColors: false, reducedTransparency: false };
const caps = { transparent_backdrop: true, transparency_effects: true };
const glass = { ...DEFAULT_APPEARANCE, mode: "glass" as const, motion: "system" as const };

describe("decideMode", () => {
  it("defaults to classic", () => {
    expect(DEFAULT_APPEARANCE).toMatchObject({ mode: "classic", motion: "off" });
  });

  it("keeps glass on a capable machine", () => {
    expect(decideMode(glass, ok, caps)).toEqual({ mode: "glass" });
  });

  it("goes flat for each machine condition, even when the user picked glass", () => {
    expect(decideMode(glass, { ...ok, webgl: false }, caps)).toEqual({ mode: "flat", reason: "no-gpu" });
    expect(decideMode(glass, { ...ok, forcedColors: true }, caps)).toEqual({ mode: "flat", reason: "high-contrast" });
    expect(decideMode(glass, { ...ok, reducedTransparency: true }, caps)).toEqual({
      mode: "flat",
      reason: "reduced-transparency",
    });
    expect(decideMode(glass, ok, { ...caps, transparency_effects: false })).toEqual({
      mode: "flat",
      reason: "reduced-transparency",
    });
    expect(decideMode(glass, ok, caps, true)).toEqual({ mode: "flat", reason: "broken" });
  });

  it("goes flat when the user picked flat", () => {
    expect(decideMode({ ...glass, mode: "flat" }, ok, caps)).toEqual({ mode: "flat", reason: "user" });
  });
});

describe("classic", () => {
  const classic = { ...glass, mode: "classic" as const };
  it("is never pushed to flat by the machine", () => {
    const blocked = { webgl: false, forcedColors: true, reducedTransparency: true };
    expect(decideMode(classic, ok, caps)).toEqual({ mode: "classic" });
    expect(decideMode(classic, blocked, { ...caps, transparency_effects: false }, true)).toEqual({ mode: "classic" });
  });

  it("keeps blur and wallpaper for a later switch back to glass", () => {
    expect(sanitize({ ...classic, blur: 12, wallpaper: "bien" }, ["nui", "bien"])).toEqual({
      ...classic,
      blur: 12,
      wallpaper: "bien",
    });
  });

  it("draws its own frame in every style", () => {
    expect(FRAME).toEqual({ glass: "custom", flat: "custom", classic: "custom" });
  });
});

describe("sanitize", () => {
  const scenes = ["nui", "bien"];
  it("cleans unknown values", () => {
    expect(sanitize(null, scenes)).toEqual(DEFAULT_APPEARANCE);
    expect(sanitize({ mode: "neon" as never, blur: 99, wallpaper: "moon" }, scenes)).toEqual({
      mode: "classic",
      blur: 40,
      wallpaper: "nui",
      motion: "off",
      theme: "system",
    });
    expect(sanitize({ mode: "flat", blur: -4, wallpaper: "transparent" }, scenes)).toEqual({
      mode: "flat",
      blur: 0,
      wallpaper: "transparent",
      motion: "off",
      theme: "system",
    });
    expect(sanitize({ wallpaper: "bien" }, scenes).wallpaper).toBe("bien");
    expect(sanitize({ wallpaper: "none" }, scenes).wallpaper).toBe("none");
    expect(sanitize({ motion: "on" }, scenes).motion).toBe("on");
    expect(sanitize({ motion: "fast" as never }, scenes).motion).toBe("off");
    expect(sanitize({ theme: "light" }, scenes).theme).toBe("light");
    expect(sanitize({ theme: "sepia" as never }, scenes).theme).toBe("system");
  });
});

describe("reduceMotion", () => {
  it("follows Windows only on system", () => {
    expect(reduceMotion("system", true)).toBe(true);
    expect(reduceMotion("system", false)).toBe(false);
    expect(reduceMotion("on", true)).toBe(false);
    expect(reduceMotion("off", false)).toBe(true);
  });
});

describe("transparent background contrast", () => {
  type Api = {
    minFill(px: number[], glass: number[], text: number[], ratio?: number): number;
  };
  let lg: Api;
  beforeAll(async () => {
    (globalThis as { document?: unknown }).document = { documentElement: {} };
    await import("../src/vendor/liquid-glass/liquid-glass.js");
    lg = (globalThis as unknown as { LiquidGlass: Api }).LiquidGlass;
  });

  // Desktop behind the window can be anything: test the two extremes.
  const desktops = [255, 255, 255, 255, 0, 0, 0, 255];
  // --lg-surface / --lg-text of liquid-glass.css, light and dark.
  const looks = [
    { glass: [255, 255, 255], text: [22, 32, 46] },
    { glass: [21, 28, 44], text: [234, 240, 249] },
  ];

  it("panes stay readable at 4.5:1", () => {
    for (const { glass, text } of looks) {
      expect(lg.minFill(desktops, glass, text, 4.5)).toBeLessThanOrEqual(TRANSPARENT_PANE_OPACITY);
    }
  });

  it("nav and bar stay readable at 4.5:1", () => {
    const fill = 88 - (60 * TRANSPARENT_CLEAR) / 100;
    for (const { glass, text } of looks) {
      expect(lg.minFill(desktops, glass, text, 4.5)).toBeLessThanOrEqual(fill);
    }
  });
});
