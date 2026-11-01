import { copyFile, readFile, writeFile } from "node:fs/promises";
import { join, dirname } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds, backups, modsConfigXml } from "./sandbox";
import { button } from "./ui";

const SORTED = ["ludeon.rimworld", "ludeon.rimworld.biotech", "test.mod.workshop", "test.mod.a"];

test("Save writes the new order and backs up the previous file", async ({ app }) => {
  await button(app.page, "Sort").click();
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();

  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(saved)).toEqual(SORTED);
  expect(saved.startsWith("﻿")).toBe(true);
  expect(saved.replace(/\r\n/g, "")).not.toContain("\n");
  expect(saved).toBe(modsConfigXml(SORTED));

  const [backup, ...others] = await backups(app.sandbox);
  expect(others).toHaveLength(0);
  const previous = await readFile(join(dirname(app.sandbox.modsConfigPath), backup), "utf8");
  expect(previous).toBe(modsConfigXml(INITIAL_ACTIVE));
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("saving an unchanged list leaves the file byte-identical", async ({ app }) => {
  const before = await readFile(app.sandbox.modsConfigPath);
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();
  expect((await readFile(app.sandbox.modsConfigPath)).equals(before)).toBe(true);
});

/** What a half-written ModsConfig.xml looks like: it stops before closing its tags. */
const DAMAGED = "<ModsConfigData>\n  <activeMods>\n    <li>ludeon.rimworld</li>\n";
/** What the fixture install's Version.txt says. */
const GAME_VERSION = "1.7.9999 rev1";

function damagedDialog(app: App) {
  return app.page.getByRole("alertdialog", { name: "The game's mod list file is damaged" });
}

/** Sorts the list so there is something to save, then breaks the game's file. */
async function damageModsConfig(app: App) {
  await button(app.page, "Sort").click();
  await writeFile(app.sandbox.modsConfigPath, DAMAGED, "utf8");
  await button(app.page, /^Save/).click();
  await expect(damagedDialog(app)).toBeVisible();
}

test("Save with a damaged ModsConfig.xml offers to regenerate it and keeps a copy", async ({
  app,
}) => {
  await damageModsConfig(app);
  // Nothing is touched until the user decides.
  expect(await readFile(app.sandbox.modsConfigPath, "utf8")).toBe(DAMAGED);
  expect(await backups(app.sandbox)).toHaveLength(0);

  await damagedDialog(app).getByRole("button", { name: "Regenerate and save" }).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();

  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(saved)).toEqual(SORTED);
  expect(saved).toContain(`<version>${GAME_VERSION}</version>`);
  expect(saved).toMatch(
    /<knownExpansions>\s*<li>ludeon\.rimworld\.biotech<\/li>\s*<\/knownExpansions>/,
  );
  const [backup, ...others] = await backups(app.sandbox);
  expect(others).toHaveLength(0);
  expect(await readFile(join(dirname(app.sandbox.modsConfigPath), backup), "utf8")).toBe(DAMAGED);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("Cancel on the damaged file warning leaves the file and the unsaved changes", async ({
  app,
}) => {
  await damageModsConfig(app);

  await damagedDialog(app).getByRole("button", { name: "Cancel" }).click();
  await expect(damagedDialog(app)).toHaveCount(0);
  expect(await readFile(app.sandbox.modsConfigPath, "utf8")).toBe(DAMAGED);
  expect(await backups(app.sandbox)).toHaveLength(0);
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
});

/** A harmless Windows program standing in for the game's executable, so it can be found running. */
async function installFakeGame(app: App): Promise<void> {
  const standIn = join(process.env.SystemRoot ?? "C:/Windows", "System32", "hostname.exe");
  await copyFile(standIn, join(app.sandbox.gameDir, "RimWorldWin64.exe"));
}

function runningDialog(app: App) {
  return app.page.getByRole("alertdialog", { name: "RimWorld is running" });
}

test.describe("when the game is running", () => {
  test.use({ runningGames: "RimWorldWin64.exe" });

  test("Save warns that the game overwrites the list on exit, and Cancel doesn't save", async ({
    app,
  }) => {
    await installFakeGame(app);
    await button(app.page, "Sort").click();
    await button(app.page, /^Save/).click();

    await expect(runningDialog(app)).toBeVisible();
    await expect(runningDialog(app)).toContainText("RimWorld rewrites the active mod list");
    await runningDialog(app).getByRole("button", { name: "Cancel" }).click();
    await expect(runningDialog(app)).toHaveCount(0);

    await app.page.waitForTimeout(300);
    expect(await readFile(app.sandbox.modsConfigPath, "utf8")).toBe(modsConfigXml(INITIAL_ACTIVE));
    await expect(app.page.getByText(/^Saved \d+ active mods$/)).toHaveCount(0);
    await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
  });

  test("Save anyway writes the list", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Sort").click();
    await button(app.page, /^Save/).click();
    await runningDialog(app).getByRole("button", { name: "Save anyway" }).click();

    await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();
    const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
    expect(activeIds(saved)).toEqual(SORTED);
  });
});
