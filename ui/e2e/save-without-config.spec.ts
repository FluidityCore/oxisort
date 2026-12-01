import { readFile, readdir, rm } from "node:fs/promises";
import { dirname, join } from "node:path";

import { expect, test, type App } from "./app";
import { backups } from "./sandbox";
import { button, listIds } from "./ui";

const NO_LIST_TOAST = "The game hasn't created its active mod list yet";
/** What the fixture install's Version.txt says. */
const GAME_VERSION = "1.7.9999 rev1";

/**
 * The game never created ModsConfig.xml: delete it and scan again. The instance forgets the list it
 * took from the file at startup, as one that never had a list would: until it saves, an instance
 * keeps that copy whatever happens to the game's file (docs/instance-active-lists.md).
 */
async function withoutModsConfig(app: App) {
  await rm(app.sandbox.modsConfigPath);
  await rm(join(app.sandbox.configDir, "rimworld", "active-list.json"));
  await button(app.page, "Rescan").click();
  await expect(app.page.getByText(NO_LIST_TOAST)).toBeVisible();
}

test("Save stays enabled and creates ModsConfig.xml with the game's version and expansions", async ({
  app,
}) => {
  await withoutModsConfig(app);
  const active = await listIds(app.page, "active");
  expect(active.length).toBeGreaterThan(0);

  await expect(button(app.page, /^Save/)).toBeEnabled();
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText(`Saved ${active.length} active mods`)).toBeVisible();

  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(saved).toContain(`<version>${GAME_VERSION}</version>`);
  const listed = [...saved.matchAll(/<li>(.*?)<\/li>/g)].map((match) => match[1]);
  expect(listed).toEqual([...active, "ludeon.rimworld.biotech"]);
  expect(saved).toMatch(
    /<knownExpansions>\s*<li>ludeon\.rimworld\.biotech<\/li>\s*<\/knownExpansions>/,
  );
  // There was nothing to back up.
  expect(await backups(app.sandbox)).toHaveLength(0);
  expect(await readdir(dirname(app.sandbox.modsConfigPath))).not.toContain("ModsConfig.xml.tmp");
});

test("saving again after the file was created backs it up", async ({ app }) => {
  await withoutModsConfig(app);
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText(/^Saved \d+ active mods$/)).toBeVisible();

  await button(app.page, "Sort").click();
  await button(app.page, /^Save/).click();
  await expect.poll(async () => (await backups(app.sandbox)).length).toBe(1);
});

test("Ctrl+S saves too when the game hasn't created the list", async ({ app }) => {
  await withoutModsConfig(app);
  await app.page.keyboard.press("Control+S");
  await expect(app.page.getByText(/^Saved \d+ active mods$/)).toBeVisible();
  expect(await readFile(app.sandbox.modsConfigPath, "utf8")).toContain("<activeMods>");
});
