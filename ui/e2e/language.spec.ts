import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { chooseMenuItem, menuBarItem } from "./ui";

async function savedLanguage(configDir: string): Promise<string | null> {
  const text = await readFile(join(configDir, "app.json"), "utf8");
  return (JSON.parse(text) as { language: string | null }).language;
}

test("the app starts in English and switching to Spanish applies at once", async ({ app }) => {
  const { page } = app;
  await chooseMenuItem(page, "File", "Settings…");
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("heading", { name: "Settings" })).toBeVisible();

  await dialog.getByRole("combobox", { name: "Language" }).selectOption({ label: "Español" });

  await expect(dialog.getByRole("heading", { name: "Configuración", exact: true })).toBeVisible();
  await expect(dialog.getByRole("combobox", { name: "Idioma" })).toHaveValue("es");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(menuBarItem(page, "Archivo")).toBeVisible();
  await expect(menuBarItem(page, "File")).toHaveCount(0);
  expect(await savedLanguage(app.sandbox.configDir)).toBe("es");
});

test("the chosen language is remembered after a reload", async ({ app }) => {
  const { page } = app;
  await chooseMenuItem(page, "File", "Settings…");
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: "Language" }).selectOption({ label: "Español" });
  await expect(dialog.getByRole("heading", { name: "Configuración", exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  await page.reload();

  await expect(page.getByTestId("active-list")).toBeVisible();
  await expect(menuBarItem(page, "Archivo")).toBeVisible();
  await expect(menuBarItem(page, "File")).toHaveCount(0);
});

test.describe("with the interface already in Spanish", () => {
  test.use({ appSettings: { language: "es" } });

  test("switching back to English applies at once", async ({ app }) => {
    const { page } = app;
    await chooseMenuItem(page, "Archivo", "Configuración…");
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("combobox", { name: "Idioma" }).selectOption({ label: "English" });

    await expect(dialog.getByRole("heading", { name: "Settings" })).toBeVisible();
    expect(await savedLanguage(app.sandbox.configDir)).toBe("en");
  });
});
