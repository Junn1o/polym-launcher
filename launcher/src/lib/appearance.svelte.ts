import {
  DEFAULT_APPEARANCE,
  FRAME,
  NO_IMAGE,
  TRANSPARENT,
  TRANSPARENT_CLEAR,
  TRANSPARENT_PANE_OPACITY,
  decideMode,
  reduceMotion,
  sanitize,
  type Decision,
  type Env,
} from "./appearance";
import { ipc, type Appearance, type AppearanceCaps } from "./ipc";
import { sceneLabels, sceneUrls } from "./scenes";
import { installIconVars } from "./classicIcons";

const ROOT = document.documentElement;
const FORCED = "(forced-colors: active)";
const REDUCED = "(prefers-reduced-transparency: reduce)";
const MOTION = "(prefers-reduced-motion: reduce)";
const nativeMatch = window.matchMedia.bind(window);
let motionReduced = nativeMatch(MOTION).matches;

// The vendor kit reads this query itself; answering from the user's choice lets "Luôn bật" win over Windows.
window.matchMedia = (q: string) =>
  q.includes("prefers-reduced-motion")
    ? ({ matches: motionReduced, media: q, addEventListener() {}, removeEventListener() {} } as unknown as MediaQueryList)
    : nativeMatch(q);

function applyMotion() {
  motionReduced = reduceMotion(look.appearance.motion, nativeMatch(MOTION).matches);
  ROOT.toggleAttribute("data-reduce-motion", motionReduced);
}

export const look = $state<{
  appearance: Appearance;
  caps: AppearanceCaps;
  env: Env;
  decision: Decision;
  frame: "custom" | "native";
}>({
  appearance: DEFAULT_APPEARANCE,
  caps: { transparent_backdrop: false, transparency_effects: true },
  env: { webgl: false, forcedColors: false, reducedTransparency: false },
  decision: { mode: "flat", reason: "no-gpu" },
  frame: "custom",
});

let glass: Glass | null = null;
let host: HTMLElement = document.body;
let broken = false;

export const currentGlass = () => glass;

// A software renderer (SwiftShader, llvmpipe) counts as no graphics acceleration (research R2).
function probeWebgl(): boolean {
  const gl = document.createElement("canvas").getContext("webgl2", { failIfMajorPerformanceCaveat: true });
  gl?.getExtension("WEBGL_lose_context")?.loseContext();
  return !!gl;
}

function readEnv(webgl: boolean): Env {
  return { webgl, forcedColors: matchMedia(FORCED).matches, reducedTransparency: matchMedia(REDUCED).matches };
}

const scenes = () => Object.keys(sceneLabels());
const transparentOn = (a: Appearance) => a.wallpaper === TRANSPARENT && look.caps.transparent_backdrop;

function drop() {
  glass?.destroy();
  glass = null;
  ROOT.removeAttribute("data-wall");
}

function applyTheme() {
  const t = look.appearance.theme;
  if (t === "system") ROOT.removeAttribute("data-theme");
  else ROOT.setAttribute("data-theme", t);
  ROOT.style.colorScheme = t === "system" ? "" : t;
}

function apply() {
  applyMotion();
  applyTheme();
  const a = look.appearance;
  look.decision = decideMode(a, look.env, look.caps, broken);
  look.frame = FRAME[look.decision.mode];
  if (look.decision.mode === "classic" && !ROOT.style.getPropertyValue("--ci-logo")) installIconVars(ROOT);
  if (look.decision.mode === "classic") ROOT.setAttribute("data-look", "classic");
  else ROOT.removeAttribute("data-look");
  if (look.decision.mode !== "glass") return drop();
  const clear = transparentOn(a);
  // The desktop behind the window has no picture WebGL could bend: CSS glass only (research R5).
  if (glass && (glass.engine === "css") !== clear) drop();
  const prefs: Partial<GlassPrefs> = {
    ...LiquidGlass.DEFAULTS,
    ...LiquidGlass.PRESETS.chuan,
    blur: a.blur,
    ...(clear ? { lens: false, panes: "solid", solid: 100 - TRANSPARENT_PANE_OPACITY, clear: TRANSPARENT_CLEAR } : {}),
  };
  if (!glass) {
    glass = LiquidGlass.create({ prefs, host, noWebGL: clear });
    if (!clear && glass.engine === "css") {
      broken = true;
      return apply();
    }
  } else {
    glass.set(prefs);
  }
  ROOT.style.setProperty("--clear-fill", `${TRANSPARENT_PANE_OPACITY}%`);
  if (clear) ROOT.setAttribute("data-wall", TRANSPARENT);
  else ROOT.removeAttribute("data-wall");
  void glass.setWallpaper(a.wallpaper === NO_IMAGE || clear ? {} : sceneUrls(a.wallpaper));
}

// Lost GPU context (sleep, driver change): flat for the rest of the session, saved choice untouched (research R3).
function onLost(e: Event) {
  if (!glass || !(e.target instanceof Element) || !e.target.isConnected) return;
  broken = true;
  apply();
}

export async function startAppearance(el: HTMLElement = document.body): Promise<() => void> {
  host = el;
  const webgl = probeWebgl();
  const [a, caps] = await Promise.all([
    ipc.appearanceGet().catch(() => DEFAULT_APPEARANCE),
    ipc.appearanceCaps().catch(() => look.caps),
  ]);
  look.appearance = sanitize(a, scenes());
  look.caps = caps;
  look.env = readEnv(webgl);
  apply();
  const onMedia = () => {
    look.env = readEnv(webgl);
    apply();
  };
  const queries = [nativeMatch(FORCED), nativeMatch(REDUCED), nativeMatch(MOTION)];
  queries.forEach((q) => q.addEventListener("change", onMedia));
  document.addEventListener("webglcontextlost", onLost, true);
  return () => {
    queries.forEach((q) => q.removeEventListener("change", onMedia));
    document.removeEventListener("webglcontextlost", onLost, true);
    drop();
  };
}

export function setAppearance(patch: Partial<Appearance>) {
  look.appearance = sanitize({ ...look.appearance, ...patch }, scenes());
  apply();
  ipc.appearanceSet(look.appearance).catch(() => {});
}

export const resetAppearance = () => setAppearance(DEFAULT_APPEARANCE);

if (import.meta.env.DEV) Object.assign(window, { __polym: { look, setAppearance } });
