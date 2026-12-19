import type { Appearance, AppearanceCaps, Mode, Motion, Theme } from "./ipc";

export const DEFAULT_APPEARANCE: Appearance = { mode: "classic", blur: 0, wallpaper: "nui", motion: "off", theme: "system" };
export const MAX_BLUR = 40;
export const TRANSPARENT = "transparent";
export const NO_IMAGE = "none";

export type Env = { webgl: boolean; forcedColors: boolean; reducedTransparency: boolean };

export type FlatReason = "user" | "no-gpu" | "high-contrast" | "reduced-transparency" | "broken";

export type Decision = { mode: "glass" } | { mode: "flat"; reason: FlatReason } | { mode: "classic" };

// "native" puts the OS window frame back for that style (specs/012 research R2, option B).
export const FRAME: Record<Mode, "custom" | "native"> = { glass: "custom", flat: "custom", classic: "custom" };

// Why the machine cannot show glass, whatever the user picked (spec FR-008); null when it can.
export function machineBlock(env: Env, caps: AppearanceCaps, broken: boolean): Exclude<FlatReason, "user"> | null {
  if (broken) return "broken";
  if (env.forcedColors) return "high-contrast";
  if (env.reducedTransparency || !caps.transparency_effects) return "reduced-transparency";
  if (!env.webgl) return "no-gpu";
  return null;
}

export function decideMode(a: Appearance, env: Env, caps: AppearanceCaps, broken = false): Decision {
  if (a.mode === "classic") return { mode: "classic" };
  const block = machineBlock(env, caps, broken);
  if (block) return { mode: "flat", reason: block };
  if (a.mode === "flat") return { mode: "flat", reason: "user" };
  return { mode: "glass" };
}

export const BLOCK_TEXT: Record<Exclude<FlatReason, "user">, string> = {
  "no-gpu": "Máy này không có tăng tốc đồ họa nên chỉ dùng được giao diện phẳng.",
  "high-contrast": "Windows đang bật chế độ tương phản cao nên launcher dùng giao diện phẳng.",
  "reduced-transparency": "Windows đang tắt hiệu ứng trong suốt nên launcher dùng giao diện phẳng.",
  broken: "Bộ vẽ kính vừa gặp lỗi nên launcher chuyển sang giao diện phẳng tới lần mở sau.",
};

export const TRANSPARENT_BLOCK_TEXT = "Chỉ có trên Windows 11 khi bật hiệu ứng trong suốt.";

// Pane opacity on the "Trong suốt" background: enough for 4.5:1 on a white or a black desktop (research R5).
export const TRANSPARENT_PANE_OPACITY = 70;
// --lg-clear (0-100) for nav, bar and pop there; their fill is 88% - 60% * clear / 100.
export const TRANSPARENT_CLEAR = 0;

export function sanitize(a: Partial<Appearance> | null | undefined, scenes: string[]): Appearance {
  const mode: Mode = a?.mode === "glass" || a?.mode === "flat" || a?.mode === "classic" ? a.mode : DEFAULT_APPEARANCE.mode;
  const blur = Math.min(MAX_BLUR, Math.max(0, Math.round(Number(a?.blur) || 0)));
  const w = a?.wallpaper ?? "";
  const wallpaper = w === TRANSPARENT || w === NO_IMAGE || scenes.includes(w) ? w : DEFAULT_APPEARANCE.wallpaper;
  const motion: Motion = a?.motion === "system" || a?.motion === "on" || a?.motion === "off" ? a.motion : DEFAULT_APPEARANCE.motion;
  const theme: Theme = a?.theme === "light" || a?.theme === "dark" ? a.theme : "system";
  return { mode, blur, wallpaper, motion, theme };
}

// "on" keeps animations even when Windows turns animation effects off.
export const reduceMotion = (motion: Motion, systemReduce: boolean) =>
  motion === "off" || (motion === "system" && systemReduce);

export const THEME_LABELS: Record<Theme, string> = { system: "Theo Windows", light: "Sáng", dark: "Tối" };

export const MOTION_LABELS: Record<Motion, string> = { system: "Theo Windows", on: "Luôn bật", off: "Tắt" };
