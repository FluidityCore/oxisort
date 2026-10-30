import { copyFile, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { expect, test, type App } from "./app";
import { button, chooseMenuItem, modRow, settingsTab } from "./ui";

async function captureThemes(page: Page, screen: string): Promise<void> {
  const dark = await page.evaluate(() => document.documentElement.classList.contains("dark"));
  for (const theme of ["light", "dark"]) {
    await page.evaluate(
      (value) => document.documentElement.classList.toggle("dark", value === "dark"),
      theme,
    );
    await page.screenshot({
      path: test.info().outputPath(`${screen}-${theme}.png`),
      animations: "disabled",
    });
  }
  await page.evaluate((value) => document.documentElement.classList.toggle("dark", value), dark);
}

async function installFakeGame(app: App): Promise<void> {
  await copyFile(
    join(process.env.SystemRoot ?? "C:/Windows", "System32", "hostname.exe"),
    join(app.sandbox.gameDir, "RimWorldWin64.exe"),
  );
}

async function startupSetting(app: App): Promise<boolean> {
  const settings = JSON.parse(await readFile(join(app.sandbox.configDir, "app.json"), "utf8")) as {
    start_on_games_screen: boolean;
  };
  return settings.start_on_games_screen;
}

test("games, instances and mods connect through breadcrumbs", async ({ app }) => {
  const page = app.page;
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("button", { name: "Oxisort", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Games", exact: true })).toBeVisible();
  await captureThemes(page, "games");
  const gameButton = page
    .getByRole("article", { name: "RimWorld", exact: true })
    .getByRole("button");
  await gameButton.focus();
  await expect(gameButton).toBeFocused();
  await gameButton.press("Enter");
  await expect(page.getByRole("heading", { name: "RimWorld instances" })).toBeVisible();
  const card = page.getByRole("article", { name: "Default", exact: true });
  await expect(card).toContainText("Active mods: 4");
  await expect(card.getByRole("button", { name: "Delete…" })).toBeDisabled();
  await expect(card.getByRole("button", { name: "Rename…" })).toBeDisabled();
  await captureThemes(page, "instances");
  await button(page, "List").click();
  await card.getByRole("button", { name: "Open", exact: true }).press("Enter");
  await expect(page.getByTestId("active-list")).toBeVisible();
  await navigation.getByRole("button", { name: "RimWorld", exact: true }).click();
  await expect(button(page, "List")).toHaveAttribute("aria-pressed", "true");
  await captureThemes(page, "instances-list");
  await navigation.getByRole("button", { name: "Oxisort", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Games", exact: true })).toBeVisible();
});

test("leaving mods through either breadcrumb guards unsaved changes", async ({ app }) => {
  const page = app.page;
  await modRow(page, "inactive", "test.mod.oddcase").dblclick();
  for (const name of ["RimWorld", "Oxisort"]) {
    await page.getByRole("navigation").getByRole("button", { name, exact: true }).click();
    const dialog = page.getByRole("alertdialog");
    await expect(dialog).toContainText("Discard unsaved changes?");
    await dialog.getByRole("button", { name: "Keep editing", exact: true }).click();
    await expect(page.getByTestId("active-list")).toBeVisible();
  }
  await page.getByRole("navigation").getByRole("button", { name: "RimWorld", exact: true }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Discard changes" }).click();
  await expect(page.getByRole("heading", { name: "RimWorld instances" })).toBeVisible();
});

test("startup setting persists and opens the games screen on reload", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "App");
  const checkbox = app.page.getByRole("checkbox", { name: "Start on the games screen" });
  await checkbox.click();
  await expect(checkbox).toBeChecked();
  await expect.poll(() => startupSetting(app)).toBe(true);
  await app.page.reload();
  await expect(app.page.getByRole("heading", { name: "Games", exact: true })).toBeVisible();
  await app.page.getByRole("banner").getByRole("button", { name: "Settings", exact: true }).click();
  await settingsTab(app.page, "App");
  await expect(checkbox).toBeChecked();
  await checkbox.click();
  await expect(checkbox).not.toBeChecked();
  await expect.poll(() => startupSetting(app)).toBe(false);
  await app.page.reload();
  await expect(button(app.page, /^Instance$/)).toContainText("Default");
});

test.describe("starting in the library", () => {
  test.use({ appSettings: { start_on_games_screen: true } });

  test("Play opens and scans an instance before launching it", async ({ app }) => {
    await installFakeGame(app);
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    await app.page
      .getByRole("article", { name: "Default", exact: true })
      .getByRole("button", { name: "Play", exact: true })
      .click();
    await expect(app.page.getByTestId("active-list")).toBeVisible();
    await expect(app.page.getByText("Game launched", { exact: true })).toBeVisible();
  });

  test("layout storage failure still allows browsing", async ({ app }) => {
    await app.page.evaluate(() => {
      Storage.prototype.setItem = () => {
        throw new Error("unavailable");
      };
    });
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    await button(app.page, "List").click();
    await expect(button(app.page, "List")).toHaveAttribute("aria-pressed", "true");
  });
});

test("an undetected game without a saved selection starts in games and can be configured", async ({
  app,
}) => {
  await writeFile(
    join(app.sandbox.configDir, "rimworld", "settings.json"),
    JSON.stringify({ game_dir: join(app.sandbox.root, "missing") }),
  );
  await writeFile(join(app.sandbox.configDir, "app.json"), JSON.stringify({ language: "en" }));
  await app.page.reload();
  const card = app.page.getByRole("article", { name: "RimWorld", exact: true });
  await expect(card).toContainText("Not detected");
  await card.getByRole("button", { name: "Set game folder" }).click();
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Game folder", exact: true }).fill(app.sandbox.gameDir);
  await dialog.getByRole("button", { name: "Save folder", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(card).toContainText("Detected");
});

test.describe("running game confirmation from the library", () => {
  test.use({ appSettings: { start_on_games_screen: true }, runningGames: "RimWorldWin64.exe" });
  test("Play preserves the running game dialog", async ({ app }) => {
    await installFakeGame(app);
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    await app.page
      .getByRole("article", { name: "Default", exact: true })
      .getByRole("button", { name: "Play", exact: true })
      .click();
    const dialog = app.page.getByRole("alertdialog");
    await expect(dialog).toContainText("RimWorld is already running");
    await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
    await expect(app.page.getByText("Game launched", { exact: true })).toHaveCount(0);
  });
});
