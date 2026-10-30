import { stat } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import type { Catalog } from "./catalog-server";
import { missingDialog, openMissingDialog } from "./missing";
import { steamCmdScript, type SteamCmdItem } from "./steamcmd";
import { chooseMenuItem, settingsTab } from "./ui";

const CATALOG: Catalog = {
  version: 1,
  database: {
    "4001": {
      name: "Gone Mod",
      packageId: "Test.Mod.Gone",
      blacklist: { value: true, comment: "Breaks saves" },
    },
    "4002": { name: "Absent Mod", packageId: "test.mod.absent" },
  },
};

const GONE: SteamCmdItem = { id: "4001", name: "Gone Mod", packageId: "test.mod.gone" };
const ABSENT: SteamCmdItem = { id: "4002", name: "Absent Mod", packageId: "test.mod.absent" };

test.use({ catalog: CATALOG, steamCmd: { items: [GONE, ABSENT] } });

function question(app: App) {
  return app.page.getByRole("alertdialog", { name: "Download blacklisted mods?" });
}

async function exists(path: string): Promise<boolean> {
  return stat(path).then(
    () => true,
    () => false,
  );
}

/** Loads the catalog, then asks the missing-mods dialog to download both missing mods. */
async function askToDownloadMissing(app: App) {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Sorting");
  const settings = app.page.getByRole("dialog", { name: "Settings" });
  await settings.getByRole("button", { name: "Download Workshop database" }).click();
  await expect(app.page.getByText("Workshop database updated: 2 mods")).toBeVisible();
  await app.page.keyboard.press("Escape");
  await expect(settings).toBeHidden();
  await openMissingDialog(app);
  await missingDialog(app)
    .getByRole("button", { name: /Download with SteamCMD \(2\)/ })
    .click();
  await expect(question(app)).toBeVisible();
}

test("a blacklisted mod is listed with its reason before downloading", async ({ app }) => {
  await askToDownloadMissing(app);
  await expect(question(app)).toContainText("Gone Mod");
  await expect(question(app)).toContainText("Breaks saves");
  await expect(question(app)).not.toContainText("Absent Mod");
});

test("skipping the blacklisted mods downloads only the others", async ({ app }) => {
  await askToDownloadMissing(app);
  await question(app).getByRole("button", { name: "Skip blacklisted" }).click();

  const download = app.page.getByRole("dialog", { name: "Download with SteamCMD" });
  await expect(download).toBeVisible();
  await expect(app.page.getByRole("button", { name: "Done" })).toBeVisible();
  const script = await steamCmdScript(app.sandbox);
  expect(script).toContain("workshop_download_item 294100 4002");
  expect(script).not.toContain("workshop_download_item 294100 4001");
  expect(await exists(join(app.sandbox.gameDir, "Mods", "4001"))).toBe(false);
  expect(await exists(join(app.sandbox.gameDir, "Mods", "4002"))).toBe(true);
});

test("downloading anyway downloads the blacklisted mod too", async ({ app }) => {
  await askToDownloadMissing(app);
  await question(app).getByRole("button", { name: "Download anyway" }).click();

  await expect(app.page.getByRole("button", { name: "Done" })).toBeVisible();
  const script = await steamCmdScript(app.sandbox);
  expect(script).toContain("workshop_download_item 294100 4001");
  expect(script).toContain("workshop_download_item 294100 4002");
});

test("cancelling the question downloads nothing", async ({ app }) => {
  await askToDownloadMissing(app);
  await question(app).getByRole("button", { name: "Cancel" }).click();

  await expect(question(app)).toBeHidden();
  await expect(app.page.getByRole("dialog", { name: "Download with SteamCMD" })).toBeHidden();
  expect(await exists(join(app.sandbox.gameDir, "Mods", "4002"))).toBe(false);
});
