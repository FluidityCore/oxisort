import { access, mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { CONFIG_FILES, WORKSHOP_UPDATED, openedUrls, setWorkshopUpdated } from "./sandbox";
import { button, chooseMenuItem, modRow } from "./ui";

async function openTroubleshooting(app: App) {
  await chooseMenuItem(app.page, "Tools", "Troubleshooting");
  const dialog = app.page.getByRole("dialog", { name: "Troubleshooting" });
  await expect(dialog).toBeVisible();
  return dialog;
}

/** The game's config files; Oxisort's own (`.oxisort-active.*`) stay and aren't listed. */
async function configFiles(app: App): Promise<string[]> {
  const files = await readdir(app.sandbox.configFolder);
  return files.filter((file) => !file.startsWith(".oxisort"));
}

test("resetting mod settings moves only the mods' files to the trash", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset mod settings" }).click();

  const confirm = app.page.getByRole("alertdialog");
  await expect(confirm.getByTestId("reset-files")).toContainText("Mod_TestMod_Settings.xml");
  await expect(confirm).toContainText("These 2 files");
  await confirm.getByRole("button", { name: "Move to trash" }).click();

  await expect(app.page.getByText("Moved 2 files to the trash")).toBeVisible();
  expect((await configFiles(app)).sort()).toEqual(
    ["KeyPrefs.xml", "ModsConfig.xml", "Prefs.xml"].sort(),
  );
  await expect(dialog.getByRole("button", { name: "Reset mod settings" })).toHaveCount(0);
  await expect(dialog.getByRole("button", { name: "Reset game settings" })).toBeVisible();
});

test("cancelling the confirmation keeps the files", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset mod settings" }).click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click();
  expect(await configFiles(app)).toEqual(expect.arrayContaining(CONFIG_FILES.mods));
});

test("resetting game settings removes them and scans the game again", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset game settings" }).click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Move to trash" }).click();

  await expect(app.page.getByText("Moved 3 files to the trash")).toBeVisible();
  expect((await configFiles(app)).sort()).toEqual([...CONFIG_FILES.mods].sort());
  await expect(dialog).toHaveCount(0);
  // The game has no active list now, but saving is still allowed and recreates it.
  await expect(button(app.page, /^Save/)).toBeEnabled();
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText(/^Saved \d+ active mods$/)).toBeVisible();
  expect(await readFile(app.sandbox.modsConfigPath, "utf8")).toContain("<activeMods>");
});

test("resetting game settings asks before discarding unsaved changes", async ({ app }) => {
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset game settings" }).click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Move to trash" }).click();

  const discard = app.page.getByRole("alertdialog", { name: "Discard unsaved changes?" });
  await discard.getByRole("button", { name: "Keep editing" }).click();
  await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();
});

test("Verify game files opens Steam's validate page", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Verify game files through Steam" }).click();
  await expect(app.page.getByText("Steam is verifying the game files")).toBeVisible();
  expect(await openedUrls(app.sandbox)).toEqual(["steam://validate/294100"]);
});

test("the dialog can open the config folder", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await expect(dialog.getByRole("button", { name: "Open config folder" })).toBeEnabled();
});

async function openSteamUtility(app: App, button: string) {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: button, exact: true }).click();
  return app.page.getByRole("alertdialog");
}

test("resetting the game files lists what goes, keeps Mods and has Steam verify", async ({
  app,
}) => {
  const confirm = await openSteamUtility(app, "Reset game files");
  const items = confirm.getByTestId("steam-utility-items");
  await expect(items).toContainText("Data");
  await expect(items).toContainText("Version.txt");
  await expect(items).not.toContainText("Mods");
  await confirm.getByRole("button", { name: "Delete and verify" }).click();

  await expect(app.page.getByText("Game files deleted")).toBeVisible();
  expect((await readdir(app.sandbox.gameDir)).sort()).toEqual(["Mods"]);
  expect(await openedUrls(app.sandbox)).toEqual(["steam://validate/294100"]);
});

test("cancelling a Steam utility deletes nothing and opens no URL", async ({ app }) => {
  const confirm = await openSteamUtility(app, "Reset game files");
  await confirm.getByRole("button", { name: "Cancel" }).click();
  expect((await readdir(app.sandbox.gameDir)).sort()).toContain("Data");
  expect(await openedUrls(app.sandbox)).toEqual([]);
});

test("resetting the Workshop mods deletes them and has Steam download them again", async ({
  app,
}) => {
  const confirm = await openSteamUtility(app, "Reset Workshop mods");
  await expect(confirm.getByTestId("steam-utility-items")).toContainText("1000000002");
  await confirm.getByRole("button", { name: "Delete and download again" }).click();

  await expect(app.page.getByText("2 Workshop mods deleted")).toBeVisible();
  expect(await readdir(workshopFolder(app))).toEqual([]);
  expect(await openedUrls(app.sandbox)).toEqual([
    "steam://validate/294100",
    "steam://workshop_download_item/294100/1000000001",
    "steam://workshop_download_item/294100/1000000002",
  ]);
});

test("clearing the download cache deletes only Steam's downloading folder", async ({ app }) => {
  const downloading = join(steamapps(app), "downloading");
  await mkdir(join(downloading, "294100"), { recursive: true });
  const confirm = await openSteamUtility(app, "Clear cache");
  await confirm.getByRole("button", { name: "Delete folder" }).click();

  await expect(app.page.getByText("Steam's download cache is cleared")).toBeVisible();
  await expect(access(downloading)).rejects.toThrow();
  expect(await readdir(app.sandbox.gameDir)).toContain("Data");
  expect(await openedUrls(app.sandbox)).toEqual([]);
});

test("repairing the library verifies every installed game through Steam", async ({ app }) => {
  for (const id of ["294100", "1840"]) {
    await writeFile(join(steamapps(app), `appmanifest_${id}.acf`), "", "utf8");
  }
  const confirm = await openSteamUtility(app, "Repair library");
  await confirm.getByRole("button", { name: "Verify games" }).click();

  await expect(app.page.getByText("Steam is verifying 2 games")).toBeVisible();
  expect(await openedUrls(app.sandbox)).toEqual([
    "steam://validate/1840",
    "steam://validate/294100",
  ]);
});

test("cleaning orphan entries drops the items without a folder and keeps a backup", async ({
  app,
}) => {
  const acf = join(steamapps(app), "workshop", "appworkshop_294100.acf");
  await setWorkshopUpdated(app.sandbox, { ...WORKSHOP_UPDATED, "999999": 1 });
  const confirm = await openSteamUtility(app, "Clean entries");
  await expect(confirm.getByTestId("steam-utility-items")).toHaveText("999999");
  await confirm.getByRole("button", { name: "Remove entries" }).click();

  await expect(app.page.getByText("1 orphan entry removed")).toBeVisible();
  const cleaned = await readFile(acf, "utf8");
  expect(cleaned).toContain("1000000001");
  expect(cleaned).not.toContain("999999");
  expect(await readFile(`${acf}.backup`, "utf8")).toContain("999999");
});

test("a Steam utility with nothing to do says so", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Clear cache", exact: true }).click();
  await expect(app.page.getByText("There is nothing to do.")).toBeVisible();
  await expect(app.page.getByRole("alertdialog")).toHaveCount(0);
});

function steamapps(app: App): string {
  return join(app.sandbox.root, "steam-library", "steamapps");
}

function workshopFolder(app: App): string {
  return join(steamapps(app), "workshop", "content", "294100");
}
