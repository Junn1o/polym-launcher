export {};

declare global {
  type GlassPrefs = {
    on: boolean;
    panes: "liquid" | "solid";
    blur: number;
    fill: number;
    rim: number;
    clear: number;
    lens: boolean;
    bend: number;
    bendPow: number;
    dispersion: number;
    saturate: number;
    light: number;
    solid: number;
    wallBlur: number;
  };

  type Wallpaper = { day?: string; night?: string };

  interface Glass {
    readonly prefs: GlassPrefs;
    readonly engine: "webgl" | "css";
    set(p: Partial<GlassPrefs>): void;
    setWallpaper(w: Wallpaper): Promise<void>;
    kick(ms?: number): void;
    frame(): void;
    destroy(): void;
  }

  type RGB = [number, number, number];

  interface LiquidGlassApi {
    create(opts: { prefs?: Partial<GlassPrefs>; host?: HTMLElement; noWebGL?: boolean }): Glass;
    slide(opts: { nav: HTMLElement; main: HTMLElement; change: () => void; glass?: Glass | null; ms?: number }): void;
    DEFAULTS: GlassPrefs;
    PRESETS: Record<string, Partial<GlassPrefs>>;
    minFill(px: ArrayLike<number>, glass: RGB, text: RGB, ratio?: number): number;
    contrast(a: number, b: number): number;
    luminance(r: number, g: number, b: number): number;
    scene(id: string): Wallpaper;
    SCENE_LABELS: Record<string, string>;
  }

  var LiquidGlass: LiquidGlassApi;
}
