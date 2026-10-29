import { expect, test } from "@playwright/test";

import { DEFAULT_APPEARANCE, isDark, normalizeAppearance } from "./appearance";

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
    theme_mode: "dark",
    color_theme: "default",
    font_family: "default",
    font_size: "large",
  });
});
