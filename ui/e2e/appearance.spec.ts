import { readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "@playwright/test";

import { expect, test } from "./app";
import { chooseMenuItem, settingsTab } from "./ui";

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
  await settingsTab(page, "App");
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("heading", { name: "Appearance" })).toBeVisible();
  return dialog;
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

  await dialog.getByRole("combobox", { name: "Theme" }).selectOption({ label: "Dark" });
  await expect(html).toHaveClass(/\bdark\b/);
  await dialog.getByRole("combobox", { name: "Theme" }).selectOption({ label: "Light" });
  await expect(html).not.toHaveClass(/\bdark\b/);

  expect((await savedAppearance(app.sandbox.configDir)).theme_mode).toBe("light");
});

test("an accent color changes the theme tokens", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  const before = await rootStyle(page, "--primary");

  await dialog.getByRole("combobox", { name: "Accent color" }).selectOption({ label: "Rose" });

  await expect(page.locator("html")).toHaveAttribute("data-color-theme", "rose");
  expect(await rootStyle(page, "--primary")).not.toBe(before);
  expect((await savedAppearance(app.sandbox.configDir)).color_theme).toBe("rose");
});

test("a theme with its own surfaces restyles the background and is saved", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  await dialog.getByRole("combobox", { name: "Theme" }).selectOption({ label: "Dark" });
  const before = await rootStyle(page, "--background");

  await dialog.getByRole("combobox", { name: "Accent color" }).selectOption({ label: "Nord" });

  await expect(page.locator("html")).toHaveAttribute("data-color-theme", "nord");
  expect(await rootStyle(page, "--background")).not.toBe(before);
  expect(await rootStyle(page, "--background")).toBe("#2e3440");
  await expect(dialog.getByTestId("appearance-color_theme-swatch")).toBeVisible();
  expect((await savedAppearance(app.sandbox.configDir)).color_theme).toBe("nord");
});

test("the font size and the font family apply at once", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  const html = page.locator("html");

  await dialog.getByRole("combobox", { name: "Font size" }).selectOption({ label: "Large" });
  await expect(html).toHaveCSS("font-size", "18px");
  await dialog
    .getByRole("combobox", { name: "Font", exact: true })
    .selectOption({ label: "Monospace" });
  await expect(html).toHaveCSS("font-family", /monospace/);

  const saved = await savedAppearance(app.sandbox.configDir);
  expect(saved.font_size).toBe("large");
  expect(saved.font_family).toBe("mono");
});

test("the choices are remembered after a reload", async ({ app }) => {
  const { page } = app;
  const dialog = await openSettings(page);
  await dialog.getByRole("combobox", { name: "Theme" }).selectOption({ label: "Dark" });
  await dialog.getByRole("combobox", { name: "Accent color" }).selectOption({ label: "Green" });
  await dialog.getByRole("combobox", { name: "Font size" }).selectOption({ label: "Small" });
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
    await expect(dialog.getByRole("combobox", { name: "Accent color" })).toHaveValue("amber");
    await expect(dialog.getByRole("combobox", { name: "Font size" })).toHaveValue("extra_large");
  });
});
