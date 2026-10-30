import { getCurrentWebview } from "@tauri-apps/api/webview";

import type {
  Appearance_Serialize as Appearance,
  BackdropStrength,
  ColorTheme,
  Corners,
  Density,
  FontFamily,
  FontSize,
  ThemeMode,
  UiScale,
} from "@/bindings";

export type {
  Appearance,
  BackdropStrength,
  ColorTheme,
  Corners,
  Density,
  FontFamily,
  FontSize,
  ThemeMode,
  UiScale,
};

export const THEME_MODES = ["system", "light", "dark"] as const satisfies readonly ThemeMode[];
export const COLOR_THEMES = [
  "default",
  "oxide",
  "blue",
  "green",
  "rose",
  "amber",
  "violet",
  "teal",
  "orange",
  "slate",
  "nord",
  "contrast",
  "custom",
] as const satisfies readonly ColorTheme[];
/** The accent of each color theme, for the swatch beside the picker (same hues as index.css). */
export const THEME_SWATCHES = {
  default: "oklch(0.205 0 0)",
  oxide: "oklch(0.55 0.16 40)",
  blue: "oklch(0.546 0.215 262)",
  green: "oklch(0.527 0.154 150)",
  rose: "oklch(0.586 0.22 17)",
  amber: "oklch(0.666 0.179 58)",
  violet: "oklch(0.5 0.22 293)",
  teal: "oklch(0.51 0.096 186)",
  orange: "oklch(0.553 0.195 38)",
  slate: "oklch(0.372 0.044 257.3)",
  nord: "#5e81ac",
  contrast: "#000000",
  custom: "var(--primary)",
} as const satisfies Record<ColorTheme, string>;
export const FONT_FAMILIES = [
  "default",
  "system",
  "serif",
  "mono",
] as const satisfies readonly FontFamily[];
export const FONT_SIZES = [
  "small",
  "medium",
  "large",
  "extra_large",
] as const satisfies readonly FontSize[];

export const UI_SCALES = [
  "p80",
  "p90",
  "p100",
  "p110",
  "p125",
  "p150",
] as const satisfies readonly UiScale[];
export const DENSITIES = [
  "compact",
  "comfortable",
  "spacious",
] as const satisfies readonly Density[];
export const CORNERS = ["sharp", "rounded", "round"] as const satisfies readonly Corners[];
export const BACKDROP_STRENGTHS = [
  "subtle",
  "medium",
  "strong",
] as const satisfies readonly BackdropStrength[];
const ZOOM: Record<UiScale, number> = {
  p80: 0.8,
  p90: 0.9,
  p100: 1,
  p110: 1.1,
  p125: 1.25,
  p150: 1.5,
};

export const DEFAULT_APPEARANCE: Appearance = {
  theme_mode: "system",
  color_theme: "default",
  custom_accent: "#d97706",
  font_family: "default",
  font_size: "medium",
  ui_scale: "p100",
  density: "comfortable",
  corners: "rounded",
  game_backdrop: false,
  backdrop_strength: "subtle",
  reduce_motion: false,
};

/** Whether `value` is a `#rrggbb` color, the only form the custom accent takes. */
export function isHexColor(value: unknown): value is string {
  return typeof value === "string" && /^#[0-9a-f]{6}$/i.test(value);
}

const CACHE_KEY = "oxisort.appearance";

/** Whether the app is dark: the user's choice, or the system's when they follow it. */
export function isDark(mode: ThemeMode, systemDark: boolean): boolean {
  return mode === "dark" || (mode === "system" && systemDark);
}

/** Fills in whatever a saved appearance leaves out (or has from a version that knew more). */
export function normalizeAppearance(saved: unknown): Appearance {
  const source = (typeof saved === "object" && saved !== null ? saved : {}) as Partial<Appearance>;
  const pick = <K extends keyof Appearance>(key: K, allowed: readonly Appearance[K][]) =>
    allowed.includes(source[key] as Appearance[K])
      ? (source[key] as Appearance[K])
      : DEFAULT_APPEARANCE[key];
  const flag = (key: "game_backdrop" | "reduce_motion") =>
    typeof source[key] === "boolean" ? source[key] : DEFAULT_APPEARANCE[key];
  return {
    theme_mode: pick("theme_mode", THEME_MODES),
    color_theme: pick("color_theme", COLOR_THEMES),
    custom_accent: isHexColor(source.custom_accent)
      ? source.custom_accent
      : DEFAULT_APPEARANCE.custom_accent,
    font_family: pick("font_family", FONT_FAMILIES),
    font_size: pick("font_size", FONT_SIZES),
    ui_scale: pick("ui_scale", UI_SCALES),
    density: pick("density", DENSITIES),
    corners: pick("corners", CORNERS),
    game_backdrop: flag("game_backdrop"),
    backdrop_strength: pick("backdrop_strength", BACKDROP_STRENGTHS),
    reduce_motion: flag("reduce_motion"),
  };
}

function systemPrefersDark(): boolean {
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

let current = DEFAULT_APPEARANCE;

/** Puts the appearance on <html>, where index.css turns it into colors, font, size and spacing. */
export function applyAppearance(appearance: Appearance): void {
  current = normalizeAppearance(appearance);
  const root = document.documentElement;
  root.classList.toggle("dark", isDark(current.theme_mode, systemPrefersDark()));
  root.dataset.colorTheme = current.color_theme;
  root.dataset.font = current.font_family;
  root.dataset.fontSize = current.font_size;
  root.dataset.density = current.density;
  root.dataset.corners = current.corners;
  root.dataset.reduceMotion = String(current.reduce_motion);
  root.dataset.gameBackdrop = String(current.game_backdrop);
  root.dataset.backdropStrength = current.backdrop_strength;
  applyAccent(root, current.color_theme === "custom" ? current.custom_accent : null);
  applyZoom(ZOOM[current.ui_scale]);
  try {
    localStorage.setItem(CACHE_KEY, JSON.stringify(current));
  } catch {
    // Without the cache the next start just applies the saved appearance a moment later.
  }
}

const ACCENT_VARS = ["--primary", "--ring", "--sidebar-primary", "--sidebar-ring"];

/** Sets the custom accent and a readable text color on it, or removes both for a named theme. */
function applyAccent(root: HTMLElement, accent: string | null): void {
  for (const name of ACCENT_VARS) {
    if (accent) root.style.setProperty(name, accent);
    else root.style.removeProperty(name);
  }
  if (accent) root.style.setProperty("--primary-foreground", readableOn(accent));
  else root.style.removeProperty("--primary-foreground");
}

/** Black or white, whichever reads better on the `#rrggbb` color `hex`. */
export function readableOn(hex: string): string {
  const [r, g, b] = [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16) / 255);
  const luminance = 0.2126 * (r ?? 0) + 0.7152 * (g ?? 0) + 0.0722 * (b ?? 0);
  return luminance > 0.55 ? "#000000" : "#ffffff";
}

/** Zooms the whole webview; outside the app (unit tests, a plain browser) there is nothing to zoom. */
function applyZoom(factor: number): void {
  try {
    void getCurrentWebview()
      .setZoom(factor)
      .catch(() => {});
  } catch {
    // Not running inside Tauri.
  }
}

/** Applies the appearance of the last run, so the first paint already has it. */
export function applyCachedAppearance(): void {
  let cached: unknown = null;
  try {
    cached = JSON.parse(localStorage.getItem(CACHE_KEY) ?? "null");
  } catch {
    // An unreadable cache is the same as none.
  }
  applyAppearance(normalizeAppearance(cached));
}

/** Re-applies the appearance when the system's color scheme changes; returns how to stop. */
export function followSystemTheme(): () => void {
  const query = window.matchMedia("(prefers-color-scheme: dark)");
  const reapply = () => applyAppearance(current);
  query.addEventListener("change", reapply);
  return () => query.removeEventListener("change", reapply);
}
