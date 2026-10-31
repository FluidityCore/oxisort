import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { chooseMenuItem, menuBarItem, settingsDialog, settingsTab } from "./ui";

async function savedLanguage(configDir: string): Promise<string | null> {
  const text = await readFile(join(configDir, "app.json"), "utf8");
  return (JSON.parse(text) as { language: string | null }).language;
}

test("the app starts in English and switching to Spanish applies at once", async ({ app }) => {
  const { page } = app;
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Language");
  const dialog = settingsDialog(page);
  await expect(
    dialog.getByRole("heading", { name: "Language", exact: true, level: 2 }),
  ).toBeVisible();

  await dialog.getByRole("combobox", { name: "Language" }).selectOption({ label: "Español" });

  await expect(
    dialog.getByRole("heading", { name: "Idioma", exact: true, level: 2 }),
  ).toBeVisible();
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
  await settingsTab(page, "Language");
  const dialog = settingsDialog(page);
  await dialog.getByRole("combobox", { name: "Language" }).selectOption({ label: "Español" });
  await expect(
    dialog.getByRole("heading", { name: "Idioma", exact: true, level: 2 }),
  ).toBeVisible();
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
    await settingsTab(page, "Idioma");
    const dialog = settingsDialog(page);
    await dialog.getByRole("combobox", { name: "Idioma" }).selectOption({ label: "English" });

    await expect(
      dialog.getByRole("heading", { name: "Language", exact: true, level: 2 }),
    ).toBeVisible();
    expect(await savedLanguage(app.sandbox.configDir)).toBe("en");
  });
});

test("switching to Japanese translates the menus and the settings at once", async ({ app }) => {
  const { page } = app;
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Language");
  const dialog = settingsDialog(page);

  await dialog.getByRole("combobox", { name: "Language" }).selectOption({ label: "日本語" });

  await expect(dialog.getByRole("heading", { name: "言語", exact: true, level: 2 })).toBeVisible();
  await expect(dialog.getByRole("combobox", { name: "言語" })).toHaveValue("ja");
  await page.keyboard.press("Escape");
  await expect(menuBarItem(page, "ファイル")).toBeVisible();
  await expect(menuBarItem(page, "File")).toHaveCount(0);
  expect(await savedLanguage(app.sandbox.configDir)).toBe("ja");
});

test.describe("with the interface already in Russian", () => {
  test.use({ appSettings: { language: "ru" } });

  test("the menus are in Russian and every language is named in itself", async ({ app }) => {
    const { page } = app;
    await expect(menuBarItem(page, "Файл")).toBeVisible();
    await chooseMenuItem(page, "Файл", "Настройки…");
    await settingsTab(page, "Язык");
    const picker = settingsDialog(page).getByRole("combobox", { name: "Язык" });
    await expect(picker).toHaveValue("ru");
    await expect(picker.locator("option")).toHaveText([
      "Системный",
      "English",
      "Español",
      "Deutsch",
      "Français",
      "Português (Brasil)",
      "Русский",
      "简体中文",
      "繁體中文",
      "日本語",
      "한국어",
      "Türkçe",
    ]);
  });
});

test.describe("with the interface already in Traditional Chinese", () => {
  test.use({ appSettings: { language: "zh-TW" } });

  test("the menus are in Traditional Chinese", async ({ app }) => {
    await expect(menuBarItem(app.page, "檔案")).toBeVisible();
    await expect(menuBarItem(app.page, "File")).toHaveCount(0);
  });
});
