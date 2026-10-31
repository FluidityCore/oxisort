import { readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Locator, Page } from "@playwright/test";

import { expect, test } from "./app";
import { chooseMenuItem, settingsDialog, settingsTab } from "./ui";

interface SavedAppearance {
  theme_mode: string;
  color_theme: string;
  font_family: string;
  font_size: string;
}

async function savedAppearance(configDir: string): Promise<SavedAppearance> {
  const text = await readFile(join(configDir, "app.json"), "utf8");
  return (JSON.parse(text) as { appearance: SavedAppearance }).appearance;
}

async function openSettings(page: Page) {
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Appearance");
  const dialog = settingsDialog(page);
  await expect(dialog.getByRole("heading", { name: "Appearance" }).first()).toBeVisible();
  return dialog;
}

/** Picks a choice of a row of buttons (theme, font) or of the accent dots. */
async function choose(dialog: Locator, group: string, option: string) {
  await dialog
    .getByRole("radiogroup", { name: group, exact: true })
    .getByRole("radio", { name: option })
    .click();
}

/** Moves the font size slider a number of steps with the keyboard, which applies on key release. */
async function stepFontSize(dialog: Locator, steps: number) {
  const slider = dialog.getByRole("slider", { name: "Font size" });
  await slider.focus();
  const key = steps > 0 ? "ArrowRight" : "ArrowLeft";
  for (let step = 0; step < Math.abs(steps); step++) await slider.press(key);
}

function rootStyle(page: Page, property: string) {
  return page.evaluate(
    (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim(),
    property,
  );
}

test("light and dark apply at once and are saved", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  const html = page.locator("html");

  await choose(dialog, "Theme", "Dark");
  await expect(html).toHaveClass(/\bdark\b/);
  await choose(dialog, "Theme", "Light");
  await expect(html).not.toHaveClass(/\bdark\b/);

  expect((await savedAppearance(app.sandbox.configDir)).theme_mode).toBe("light");
});

test("an accent color changes the theme tokens", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  const before = await rootStyle(page, "--primary");

  await choose(dialog, "Accent color", "Rose");

  await expect(page.locator("html")).toHaveAttribute("data-color-theme", "rose");
  expect(await rootStyle(page, "--primary")).not.toBe(before);
  expect((await savedAppearance(app.sandbox.configDir)).color_theme).toBe("rose");
});

test("a theme with its own surfaces restyles the background and is saved", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  await choose(dialog, "Theme", "Dark");
  const before = await rootStyle(page, "--background");

  await choose(dialog, "Accent color", "Nord");

  await expect(page.locator("html")).toHaveAttribute("data-color-theme", "nord");
  expect(await rootStyle(page, "--background")).not.toBe(before);
  expect(await rootStyle(page, "--background")).toBe("#2e3440");
  await expect(
    dialog.getByRole("radiogroup", { name: "Accent color" }).getByRole("radio", { name: "Nord" }),
  ).toHaveAttribute("aria-checked", "true");
  expect((await savedAppearance(app.sandbox.configDir)).color_theme).toBe("nord");
});

test("the font size and the font family apply at once", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  const html = page.locator("html");

  await stepFontSize(dialog, 1);
  await expect(html).toHaveCSS("font-size", "18px");
  await choose(dialog, "Font", "Monospace");
  await expect(html).toHaveCSS("font-family", /monospace/);

  const saved = await savedAppearance(app.sandbox.configDir);
  expect(saved.font_size).toBe("large");
  expect(saved.font_family).toBe("mono");
});

test("the choices are remembered after a reload", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  await choose(dialog, "Theme", "Dark");
  await choose(dialog, "Accent color", "Green");
  await stepFontSize(dialog, -1);
  await expect(page.locator("html")).toHaveCSS("font-size", "14px");

  await page.reload();

  const html = page.locator("html");
  await expect(page.getByTestId("active-list")).toBeVisible();
  await expect(html).toHaveClass(/\bdark\b/);
  await expect(html).toHaveAttribute("data-color-theme", "green");
  await expect(html).toHaveCSS("font-size", "14px");
});

test.describe("with a saved appearance", () => {
  test.use({
    appSettings: {
      appearance: { theme_mode: "light", color_theme: "amber", font_size: "extra_large" },
    },
  });

  test("it is applied at start and shown in the settings", async ({ app }) => {
    const { page } = app;
    const html = page.locator("html");
    await expect(html).toHaveAttribute("data-color-theme", "amber");
    await expect(html).toHaveCSS("font-size", "20px");
    await expect(html).not.toHaveClass(/\bdark\b/);

    const dialog = await openSettings(page);
    await expect(
      dialog
        .getByRole("radiogroup", { name: "Accent color" })
        .getByRole("radio", { name: "Amber" }),
    ).toHaveAttribute("aria-checked", "true");
    await expect(dialog.getByRole("slider", { name: "Font size" })).toHaveAttribute(
      "aria-valuetext",
      "Extra large",
    );
  });
});
