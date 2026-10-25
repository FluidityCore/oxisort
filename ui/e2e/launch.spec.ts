import { copyFile, readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds } from "./sandbox";
import { button, modRow } from "./ui";

/** A harmless Windows program standing in for the game: it prints and exits. */
async function installFakeGame(app: App): Promise<void> {
  const standIn = join(process.env.SystemRoot ?? "C:/Windows", "System32", "hostname.exe");
  await copyFile(standIn, join(app.sandbox.gameDir, "RimWorldWin64.exe"));
}

test("Play starts the game", async ({ app }) => {
  await installFakeGame(app);
  await button(app.page, "Play").click();
  await expect(app.page.getByText("Game launched")).toBeVisible();
  await expect(app.page.getByRole("alertdialog")).not.toBeVisible();
});

test.describe("when the game is already running", () => {
  test.use({ runningGames: "RimWorldWin64.exe" });

  test("Play warns and Cancel leaves the game closed", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Play").click();
    const dialog = app.page.getByRole("alertdialog");
    await expect(dialog).toContainText("RimWorld is already running");
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).not.toBeVisible();
    await app.page.waitForTimeout(300);
    await expect(app.page.getByText("Game launched")).not.toBeVisible();
  });

  test("Launch anyway starts the game", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Play").click();
    await app.page.getByRole("alertdialog").getByRole("button", { name: "Launch anyway" }).click();
    await expect(app.page.getByText("Game launched")).toBeVisible();
  });
});

test("Play explains when the game executable is missing", async ({ app }) => {
  await button(app.page, "Play").click();
  await expect(app.page.getByText(/no game executable found/)).toBeVisible();
});

test("Play with unsaved changes can save them first", async ({ app }) => {
  await installFakeGame(app);
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await button(app.page, "Play").click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Save and launch" }).click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(saved)).toEqual([...INITIAL_ACTIVE, "test.mod.oddcase"]);
});

test("Play with unsaved changes can launch without saving", async ({ app }) => {
  await installFakeGame(app);
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await button(app.page, "Play").click();
  const dialog = app.page.getByRole("alertdialog");
  await dialog.getByRole("button", { name: "Launch without saving" }).click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(saved)).toEqual(INITIAL_ACTIVE);
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
});
