import type {
  Appearance_Serialize as Appearance,
  ColorTheme,
  FontFamily,
  FontSize,
  ThemeMode,
} from "@/bindings";

export type { Appearance, ColorTheme, FontFamily, FontSize, ThemeMode };

export const THEME_MODES = ["system", "light", "dark"] as const satisfies readonly ThemeMode[];
export const COLOR_THEMES = [
  "default",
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
] as const satisfies readonly ColorTheme[];
/** The accent of each color theme, for the swatch beside the picker (same hues as index.css). */
export const THEME_SWATCHES = {
  default: "oklch(0.205 0 0)",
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

export const DEFAULT_APPEARANCE: Appearance = {
  theme_mode: "system",
  color_theme: "default",
  font_family: "default",
  font_size: "medium",
};

const CACHE_KEY = "oxisort.appearance";

/** Whether the app is dark: the user's choice, or the system's when they follow it. */
export function isDark(mode: ThemeMode, systemDark: boolean): boolean {
  return mode === "dark" || (mode === "system" && systemDark);
}

/** Fills in whatever a saved appearance leaves out (or has from a version that knew more). */
export function normalizeAppearance(saved: unknown): Appearance {
  const source = typeof saved === "object" && saved !== null ? saved : {};
  const pick = <K extends keyof Appearance>(key: K, allowed: readonly Appearance[K][]) => {
    const value = (source as Partial<Appearance>)[key];
    return allowed.includes(value as Appearance[K]) ? (value as Appearance[K]) : undefined;
  };
  return {
    theme_mode: pick("theme_mode", THEME_MODES) ?? DEFAULT_APPEARANCE.theme_mode,
    color_theme: pick("color_theme", COLOR_THEMES) ?? DEFAULT_APPEARANCE.color_theme,
    font_family: pick("font_family", FONT_FAMILIES) ?? DEFAULT_APPEARANCE.font_family,
    font_size: pick("font_size", FONT_SIZES) ?? DEFAULT_APPEARANCE.font_size,
  };
}

function systemPrefersDark(): boolean {
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

let current = DEFAULT_APPEARANCE;

/** Puts the appearance on <html>, where index.css turns it into colors, font and size. */
export function applyAppearance(appearance: Appearance): void {
  current = normalizeAppearance(appearance);
  const root = document.documentElement;
  root.classList.toggle("dark", isDark(current.theme_mode, systemPrefersDark()));
  root.dataset.colorTheme = current.color_theme;
  root.dataset.font = current.font_family;
  root.dataset.fontSize = current.font_size;
  try {
    localStorage.setItem(CACHE_KEY, JSON.stringify(current));
  } catch {
    // Without the cache the next start just applies the saved appearance a moment later.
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
