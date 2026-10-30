import { expect, test } from "@playwright/test";

import { DEFAULT_APPEARANCE, isDark, normalizeAppearance, readableOn } from "./appearance";

test("the system mode follows the system, the others ignore it", () => {
  expect(isDark("system", true)).toBe(true);
  expect(isDark("system", false)).toBe(false);
  expect(isDark("dark", false)).toBe(true);
  expect(isDark("light", true)).toBe(false);
});

test("nothing saved means how the app always looked", () => {
  expect(normalizeAppearance(null)).toEqual(DEFAULT_APPEARANCE);
  expect(normalizeAppearance("dark")).toEqual(DEFAULT_APPEARANCE);
  expect(normalizeAppearance({})).toEqual(DEFAULT_APPEARANCE);
});

test("a saved choice is kept and what is missing or unknown falls back to the default", () => {
  const saved = { theme_mode: "dark", color_theme: "purple", font_size: "large" };
  expect(normalizeAppearance(saved)).toEqual({
    ...DEFAULT_APPEARANCE,
    theme_mode: "dark",
    font_size: "large",
  });
});

test("a custom accent must be a #rrggbb color", () => {
  expect(normalizeAppearance({ custom_accent: "#12AB34" }).custom_accent).toBe("#12AB34");
  for (const bad of ["12ab34", "#12ab3", "red", "#12ab34; color: red", 7]) {
    expect(normalizeAppearance({ custom_accent: bad }).custom_accent).toBe(
      DEFAULT_APPEARANCE.custom_accent,
    );
  }
});

test("text on an accent is black on light colors and white on dark ones", () => {
  expect(readableOn("#ffeb3b")).toBe("#000000");
  expect(readableOn("#1e3a8a")).toBe("#ffffff");
});
