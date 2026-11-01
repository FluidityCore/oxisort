import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { chooseMenuItem, chooseOption, menuBarItem, settingsDialog, settingsTab } from "./ui";

async function savedLanguage(configDir: string): Promise<string | null> {
  const text = await readFile(join(configDir, "app.json"), "utf8");
  return (JSON.parse(text) as { language: string | null }).language;
}

test("the app starts in English and switching to Spanish applies at once", async ({ app }) => {
  const { page } = app;
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Appearance");
  const dialog = settingsDialog(page);
  await expect(
    dialog.getByRole("heading", { name: "Appearance", exact: true, level: 2 }),
  ).toBeVisible();

  await chooseOption(dialog.getByRole("combobox", { name: "Language" }), "Español");

  await expect(
    dialog.getByRole("heading", { name: "Apariencia", exact: true, level: 2 }),
  ).toBeVisible();
  await expect(dialog.getByRole("combobox", { name: "Idioma" })).toHaveText("Español");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(menuBarItem(page, "Archivo")).toBeVisible();
  await expect(menuBarItem(page, "File")).toHaveCount(0);
  expect(await savedLanguage(app.sandbox.configDir)).toBe("es");
});

test("the chosen language is remembered after a reload", async ({ app }) => {
  const { page } = app;
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Appearance");
  const dialog = settingsDialog(page);
  await chooseOption(dialog.getByRole("combobox", { name: "Language" }), "Español");
  await expect(
    dialog.getByRole("heading", { name: "Apariencia", exact: true, level: 2 }),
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
    await settingsTab(page, "Apariencia");
    const dialog = settingsDialog(page);
    await chooseOption(dialog.getByRole("combobox", { name: "Idioma" }), "English");

    await expect(
      dialog.getByRole("heading", { name: "Appearance", exact: true, level: 2 }),
    ).toBeVisible();
    expect(await savedLanguage(app.sandbox.configDir)).toBe("en");
  });
});

test("switching to Japanese translates the menus and the settings at once", async ({ app }) => {
  const { page } = app;
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Appearance");
  const dialog = settingsDialog(page);

  await chooseOption(dialog.getByRole("combobox", { name: "Language" }), "日本語");

  await expect(dialog.getByRole("heading", { name: "外観", exact: true, level: 2 })).toBeVisible();
  await expect(dialog.getByRole("combobox", { name: "言語" })).toHaveText("日本語");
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
    await settingsTab(page, "Внешний вид");
    const picker = settingsDialog(page).getByRole("combobox", { name: "Язык" });
    await expect(picker).toHaveText("Русский");
    await picker.click();
    await expect(page.getByRole("option")).toHaveText([
      /^Системный \(сейчас /,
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
