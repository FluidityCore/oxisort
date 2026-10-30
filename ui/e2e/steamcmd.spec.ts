import { stat } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import type { Catalog } from "./catalog-server";
import { missingDialog, openMissingDialog } from "./missing";
import { WORKSHOP_UPDATED } from "./sandbox";
import { steamCmdScript, type SteamCmdItem } from "./steamcmd";
import { button, chooseMenuItem, modRow, settingsTab } from "./ui";

const CATALOG: Catalog = {
  version: 1,
  database: {
    "4001": { name: "Gone Mod", packageId: "Test.Mod.Gone" },
    "4002": { name: "Absent Mod", packageId: "test.mod.absent" },
  },
};

const GONE: SteamCmdItem = { id: "4001", name: "Gone Mod", packageId: "test.mod.gone" };
const ABSENT: SteamCmdItem = { id: "4002", name: "Absent Mod", packageId: "test.mod.absent" };

function modsFolder(app: App, ...path: string[]): string {
  return join(app.sandbox.gameDir, "Mods", ...path);
}

async function exists(path: string): Promise<boolean> {
  return stat(path).then(
    () => true,
    () => false,
  );
}

function item(app: App, id: string) {
  return app.page.getByTestId("steamcmd-item").and(app.page.locator(`[data-item-id="${id}"]`));
}

async function downloadCatalog(app: App) {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Sorting");
  const dialog = app.page.getByRole("dialog", { name: "Settings" });
  await dialog.getByRole("button", { name: "Download Workshop database" }).click();
  await expect(app.page.getByText("Workshop database updated: 2 mods")).toBeVisible();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

/** Opens the missing-mods dialog with the catalog loaded and starts the SteamCMD download. */
async function downloadMissing(app: App) {
  await downloadCatalog(app);
  await openMissingDialog(app);
  await missingDialog(app)
    .getByRole("button", { name: /Download with SteamCMD \(2\)/ })
    .click();
  await expect(app.page.getByRole("dialog", { name: "Download with SteamCMD" })).toBeVisible();
}

test.use({ catalog: CATALOG });

test.describe("with SteamCMD installed", () => {
  test.use({ steamCmd: { items: [GONE, ABSENT] } });

  test("a missing mod is downloaded, linked into the Mods folder and shows after the rescan", async ({
    app,
  }) => {
    await downloadMissing(app);

    await expect(item(app, "4001")).toHaveAttribute("data-state", "Downloaded");
    await expect(item(app, "4002")).toHaveAttribute("data-state", "Downloaded");
    await expect(app.page.getByTestId("steamcmd-log")).toContainText("Success. Downloaded item");
    await expect(app.page.getByRole("button", { name: "Done" })).toBeVisible();
    expect(await exists(modsFolder(app, "4001", "About", "About.xml"))).toBe(true);
    expect(await exists(modsFolder(app, "4002", "About", "About.xml"))).toBe(true);

    await app.page.getByRole("button", { name: "Done" }).click();
    await expect(modRow(app.page, "active", "test.mod.gone")).toBeVisible();
    await expect(button(app.page, /\d+ missing/)).toHaveCount(0);
  });

  test("the script logs in anonymously and asks for each item of the game", async ({ app }) => {
    await downloadMissing(app);
    await expect(item(app, "4001")).toHaveAttribute("data-state", "Downloaded");

    const script = await steamCmdScript(app.sandbox);
    expect(script[0]).toMatch(/^force_install_dir ".+"$/);
    expect(script.slice(1)).toEqual([
      "login anonymous",
      "workshop_download_item 294100 4001",
      "workshop_download_item 294100 4002",
      "quit",
    ]);
  });

  test("Settings shows SteamCMD as installed and validate reaches the script", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Tools");
    const dialog = app.page.getByRole("dialog", { name: "Settings" });
    await expect(dialog.getByTestId("steamcmd-status")).toHaveText("Installed");
    await dialog.getByRole("checkbox", { name: "Validate downloads" }).click();
    await dialog.getByRole("button", { name: "Save SteamCMD options" }).click();
    await expect(app.page.getByText("SteamCMD options saved")).toBeVisible();
    await app.page.keyboard.press("Escape");

    await downloadMissing(app);
    await expect(item(app, "4001")).toHaveAttribute("data-state", "Downloaded");
    const script = await steamCmdScript(app.sandbox);
    expect(script).toContain("workshop_download_item 294100 4001 validate");
  });
});

test.describe("when SteamCMD fails an item", () => {
  test.use({ steamCmd: { items: [GONE, { id: "4002", fails: "Access Denied" }] } });

  test("the failure is reported and the other mod is still installed", async ({ app }) => {
    await downloadMissing(app);

    await expect(item(app, "4001")).toHaveAttribute("data-state", "Downloaded");
    await expect(item(app, "4002")).toHaveAttribute("data-state", "Failed");
    await expect(item(app, "4002")).toContainText("Access Denied");
    expect(await exists(modsFolder(app, "4001"))).toBe(true);
    expect(await exists(modsFolder(app, "4002"))).toBe(false);

    await app.page.getByRole("button", { name: "Done" }).click();
    await expect(modRow(app.page, "active", "test.mod.gone")).toBeVisible();
    await expect(missingDialog(app)).toHaveCount(0);
    await expect(button(app.page, "1 missing")).toBeVisible();
  });
});

test.describe("when SteamCMD says nothing about an item", () => {
  test.use({ steamCmd: { items: [GONE] } });

  test("that item is reported as not downloaded", async ({ app }) => {
    await downloadMissing(app);
    await expect(item(app, "4001")).toHaveAttribute("data-state", "Downloaded");
    await expect(item(app, "4002")).toHaveAttribute("data-state", "Failed");
    await expect(item(app, "4002")).toContainText("SteamCMD didn't report on it");
  });
});

test.describe("without SteamCMD", () => {
  test("Settings offers to install it and downloading explains what is missing", async ({
    app,
  }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Tools");
    const dialog = app.page.getByRole("dialog", { name: "Settings" });
    await expect(dialog.getByTestId("steamcmd-status")).toHaveText("Not installed");
    await expect(dialog.getByRole("button", { name: "Install SteamCMD" })).toBeEnabled();
    await expect(dialog.getByRole("button", { name: "Clear cache" })).toHaveCount(0);
    await app.page.keyboard.press("Escape");

    await downloadCatalog(app);
    await openMissingDialog(app);
    await missingDialog(app)
      .getByRole("button", { name: /Download with SteamCMD/ })
      .click();
    await expect(app.page.getByText(/SteamCMD isn't installed/)).toBeVisible();
    await expect(app.page.getByRole("dialog", { name: "Download with SteamCMD" })).toHaveCount(0);
    await expect(missingDialog(app)).toBeVisible();
  });
});

test.describe("updating a mod", () => {
  const NEWER = 1_800_000_000;
  const WORKSHOP_ITEM = "1000000001";

  test.use({
    steam: {
      items: [
        { id: WORKSHOP_ITEM, title: "Test Workshop Mod", time_updated: NEWER },
        { id: "1000000002", title: "Test Mod A", time_updated: WORKSHOP_UPDATED["1000000002"] },
      ],
    },
    steamCmd: {
      items: [{ id: WORKSHOP_ITEM, name: "Test Workshop Mod", packageId: "test.mod.workshop" }],
    },
  });

  test("Update with SteamCMD downloads the newer version of each outdated mod", async ({ app }) => {
    await chooseMenuItem(app.page, "Mods", "Check for mod updates");
    const updates = app.page.getByRole("dialog", { name: "Updates" });
    await updates.getByRole("button", { name: "Update with SteamCMD" }).click();

    await expect(item(app, WORKSHOP_ITEM)).toHaveAttribute("data-state", "Downloaded");
    await expect(item(app, WORKSHOP_ITEM)).toContainText("Test Workshop Mod");
    expect(await steamCmdScript(app.sandbox)).toContain(
      `workshop_download_item 294100 ${WORKSHOP_ITEM}`,
    );
  });
});
