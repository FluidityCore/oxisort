import { access, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { addMod } from "./sandbox";
import { steamHelperArgs } from "./steam-helper";
import { steamCmdScript, type SteamCmdItem } from "./steamcmd";
import { modRow } from "./ui";

const LOCAL = "test.mod.a";
const WORKSHOP = "test.mod.workshop";
const OFFICIAL = "ludeon.rimworld";
const WORKSHOP_ITEM = "1000000001";
const CMD_ITEM = "5001";
const MOVE_ITEM = "5002";
const OWN_ITEM = "2000000001";

const GAME = ["steam-library", "steamapps", "common", "RimWorld"];
const WORKSHOP_FOLDER = ["steam-library", "steamapps", "workshop", "content", "294100"];
const STEAMCMD_CONTENT = ["oxisort", "steamcmd", "steam", "steamapps", "workshop", "content"];

function seed(...path: string[]): string {
  return path.join("/");
}

const CMD_ABOUT = `<?xml version="1.0" encoding="utf-8"?>
<ModMetaData>
  <name>Cmd Mod</name>
  <packageId>test.mod.cmd</packageId>
  <supportedVersions><li>1.7</li></supportedVersions>
</ModMetaData>
`;

const CMD_MOD: SteamCmdItem = { id: CMD_ITEM, name: "Cmd Mod", packageId: "test.mod.cmd" };
const MOVE_MOD: SteamCmdItem = { id: MOVE_ITEM, name: "Mover", packageId: "test.mod.mover" };

async function exists(path: string): Promise<boolean> {
  return access(path).then(
    () => true,
    () => false,
  );
}

function modsFolder(app: App, ...path: string[]): string {
  return join(app.sandbox.gameDir, "Mods", ...path);
}

function workshopFolder(app: App, ...path: string[]): string {
  return join(app.sandbox.root, ...WORKSHOP_FOLDER, WORKSHOP_ITEM, ...path);
}

function steamCmdFolder(app: App, ...path: string[]): string {
  return join(app.sandbox.root, ...STEAMCMD_CONTENT, "294100", CMD_ITEM, ...path);
}

async function openMenu(app: App, list: "active" | "inactive", id: string) {
  await modRow(app.page, list, id).click({ button: "right" });
  await expect(app.page.getByRole("menu")).toBeVisible();
}

function submenu(app: App) {
  return app.page.getByRole("menuitem", { name: "Delete and convert" });
}

function option(app: App, name: string) {
  return app.page.getByRole("menuitem", { name, exact: true });
}

/** Asks for an option of the "Delete and convert" submenu on a mod. */
async function ask(app: App, list: "active" | "inactive", id: string, name: string) {
  await openMenu(app, list, id);
  await submenu(app).click();
  await option(app, name).click();
}

function dialog(app: App) {
  return app.page.getByRole("alertdialog");
}

async function confirm(app: App, name: string) {
  await dialog(app).getByRole("button", { name, exact: true }).click();
}

/** Writes a local mod that comes from a Workshop item, and lists it after a rescan. */
async function addLocalItem(app: App, folder: string, packageId: string, item: string) {
  await addMod(app.sandbox, folder, { name: folder, packageId });
  await writeFile(modsFolder(app, folder, "About", "PublishedFileId.txt"), item, "utf8");
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(modRow(app.page, "inactive", packageId)).toBeVisible();
}

/** Links the SteamCMD download of `CMD_ITEM` into the Mods folder, like a download does. */
async function linkSteamCmdMod(app: App) {
  await symlink(steamCmdFolder(app), modsFolder(app, CMD_ITEM), "junction");
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(modRow(app.page, "inactive", "test.mod.cmd")).toBeVisible();
}

function steamCmdItem(app: App, id: string) {
  return app.page.getByTestId("steamcmd-item").and(app.page.locator(`[data-item-id="${id}"]`));
}

test.describe("local mods", () => {
  test.use({
    seedFiles: {
      [seed(...GAME, "Mods", "test-mod-a", "Textures", "keep.dds")]: "texture",
      [seed(...GAME, "Mods", "test-mod-a", "Textures", "drop.png")]: "source",
    },
  });

  test("delete keeping .dds asks, then leaves only the textures", async ({ app }) => {
    await ask(app, "active", LOCAL, "Delete keeping .dds…");
    await expect(dialog(app).getByTestId("mod-option-list")).toContainText("Test Mod A");
    await expect(app.page.getByText("Delete this mod keeping its textures?")).toBeVisible();
    await app.page.getByRole("button", { name: "Cancel" }).click();
    expect(await exists(modsFolder(app, "test-mod-a", "About", "About.xml"))).toBe(true);

    await ask(app, "active", LOCAL, "Delete keeping .dds…");
    await confirm(app, "Delete");
    await expect(app.page.getByText("Deleted 1 mod, keeping its .dds textures")).toBeVisible();
    expect(await exists(modsFolder(app, "test-mod-a", "Textures", "keep.dds"))).toBe(true);
    expect(await exists(modsFolder(app, "test-mod-a", "Textures", "drop.png"))).toBe(false);
    expect(await exists(modsFolder(app, "test-mod-a", "About"))).toBe(false);
  });

  test("a local mod with no Workshop id can only be deleted keeping .dds", async ({ app }) => {
    await openMenu(app, "active", LOCAL);
    await submenu(app).click();
    await expect(option(app, "Delete keeping .dds…")).toBeVisible();
    for (const name of ["Convert to Workshop…", "Convert to SteamCMD…", "Convert to local…"])
      await expect(option(app, name)).toHaveCount(0);
  });

  test("official mods have no delete or convert options", async ({ app }) => {
    await openMenu(app, "active", OFFICIAL);
    await expect(submenu(app)).toHaveCount(0);
  });
});

test.describe("Workshop mods when Steam accepts", () => {
  test.use({
    steamHelperReport: { status: "done", unsubscribed: [WORKSHOP_ITEM], failed: [] },
    seedFiles: {
      [seed(...WORKSHOP_FOLDER, WORKSHOP_ITEM, "Textures", "keep.dds")]: "texture",
    },
  });

  test("delete and unsubscribe asks, unsubscribes and deletes the folder", async ({ app }) => {
    await ask(app, "active", WORKSHOP, "Delete and unsubscribe…");
    await expect(app.page.getByText("Delete and unsubscribe from this mod?")).toBeVisible();
    await expect(dialog(app).getByTestId("mod-option-list")).toContainText("Test Workshop Mod");
    await app.page.getByRole("button", { name: "Cancel" }).click();
    expect(await exists(workshopFolder(app))).toBe(true);

    await ask(app, "active", WORKSHOP, "Delete and unsubscribe…");
    await confirm(app, "Delete and unsubscribe");
    await expect(app.page.getByText("Deleted and unsubscribed from 1 mod")).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-unsubscribe",
      "294100",
      WORKSHOP_ITEM,
    ]);
    expect(await exists(workshopFolder(app))).toBe(false);
  });

  test("resubscribe clears the folder but for the textures and subscribes again", async ({
    app,
  }) => {
    await ask(app, "active", WORKSHOP, "Resubscribe…");
    await expect(app.page.getByText("Resubscribe to this mod?")).toBeVisible();
    await confirm(app, "Resubscribe");
    await expect(
      app.page.getByText("Resubscribed to 1 mod. Steam is downloading it."),
    ).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-subscribe",
      "294100",
      WORKSHOP_ITEM,
    ]);
    expect(await exists(workshopFolder(app, "Textures", "keep.dds"))).toBe(true);
    expect(await exists(workshopFolder(app, "About"))).toBe(false);
    expect(await exists(workshopFolder(app, "Assemblies"))).toBe(false);
  });

  test("convert to local copies the folder, then unsubscribes", async ({ app }) => {
    await ask(app, "active", WORKSHOP, "Convert to local…");
    await expect(app.page.getByText("Convert this mod to local?")).toBeVisible();
    await confirm(app, "Convert");
    await expect(app.page.getByText("Converted 1 mod to local")).toBeVisible();
    expect(await exists(modsFolder(app, "Test Workshop Mod", "About", "About.xml"))).toBe(true);
    expect(await exists(modsFolder(app, "Test Workshop Mod", "Textures", "keep.dds"))).toBe(true);
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-unsubscribe",
      "294100",
      WORKSHOP_ITEM,
    ]);
  });
});

test.describe("Workshop mods when Steam refuses", () => {
  test.use({
    steamHelperReport: {
      status: "done",
      unsubscribed: [],
      failed: [{ id: WORKSHOP_ITEM, reason: "Access denied" }],
    },
  });

  test("the mod is reported and its folder is kept", async ({ app }) => {
    await ask(app, "active", WORKSHOP, "Delete and unsubscribe…");
    await confirm(app, "Delete and unsubscribe");
    await expect(app.page.getByText(`Failed for ${WORKSHOP}: Access denied`)).toBeVisible();
    expect(await exists(workshopFolder(app, "About", "About.xml"))).toBe(true);
  });

  test("a failed conversion keeps the copy and says it is still subscribed", async ({ app }) => {
    await ask(app, "active", WORKSHOP, "Convert to local…");
    await confirm(app, "Convert");
    await expect(
      app.page.getByText(`Failed for ${WORKSHOP}: copied, but couldn't unsubscribe: Access denied`),
    ).toBeVisible();
    expect(await exists(modsFolder(app, "Test Workshop Mod", "About", "About.xml"))).toBe(true);
  });
});

test.describe("when Steam isn't running", () => {
  test.use({ steamHelperReport: { status: "steam_not_running", message: "no client" } });

  test("resubscribe shows an error and leaves the folder alone", async ({ app }) => {
    await ask(app, "active", WORKSHOP, "Resubscribe…");
    await confirm(app, "Resubscribe");
    await expect(app.page.getByText(/Steam isn't running/)).toBeVisible();
    expect(await exists(workshopFolder(app, "About", "About.xml"))).toBe(true);
  });
});

test.describe("local mods that come from the Workshop", () => {
  test.use({ steamHelperReport: { status: "done", subscribed: [OWN_ITEM], failed: [] } });

  test("convert to Workshop subscribes, then deletes the local copy", async ({ app }) => {
    await addLocalItem(app, "own-mod", "test.mod.own", OWN_ITEM);
    await ask(app, "inactive", "test.mod.own", "Convert to Workshop…");
    await expect(app.page.getByText("Convert this mod to a Workshop mod?")).toBeVisible();
    await confirm(app, "Convert");
    await expect(app.page.getByText(/Subscribed to 1 mod\. Steam is downloading it/)).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual(["--steam-subscribe", "294100", OWN_ITEM]);
    expect(await exists(modsFolder(app, "own-mod"))).toBe(false);
  });
});

test.describe("with SteamCMD installed", () => {
  test.use({
    steamCmd: { items: [CMD_MOD, MOVE_MOD] },
    seedFiles: {
      [seed(...STEAMCMD_CONTENT, "294100", CMD_ITEM, "About", "About.xml")]: CMD_ABOUT,
      [seed(...STEAMCMD_CONTENT, "294100", CMD_ITEM, "Textures", "keep.dds")]: "texture",
      [seed(...STEAMCMD_CONTENT, "294100", CMD_ITEM, "Defs", "old.xml")]: "<Defs/>",
    },
  });

  test("re-download clears the files but the textures and downloads them again", async ({
    app,
  }) => {
    await linkSteamCmdMod(app);
    await ask(app, "inactive", "test.mod.cmd", "Re-download with SteamCMD…");
    await expect(app.page.getByText("Re-download this mod with SteamCMD?")).toBeVisible();
    await confirm(app, "Re-download");

    await expect(steamCmdItem(app, CMD_ITEM)).toHaveAttribute("data-state", "Downloaded");
    expect(await steamCmdScript(app.sandbox)).toContain(
      `workshop_download_item 294100 ${CMD_ITEM} validate`,
    );
    expect(await exists(steamCmdFolder(app, "Textures", "keep.dds"))).toBe(true);
    expect(await exists(steamCmdFolder(app, "Defs", "old.xml"))).toBe(false);
    expect(await exists(steamCmdFolder(app, "About", "About.xml"))).toBe(true);
  });

  test("convert to local copies the download and removes its link", async ({ app }) => {
    await linkSteamCmdMod(app);
    await ask(app, "inactive", "test.mod.cmd", "Convert to local…");
    await confirm(app, "Convert");
    await expect(app.page.getByText("Converted 1 mod to local")).toBeVisible();
    expect(await exists(modsFolder(app, "Cmd Mod", "About", "About.xml"))).toBe(true);
    expect(await exists(modsFolder(app, CMD_ITEM))).toBe(false);
    expect(await exists(steamCmdFolder(app, "About", "About.xml"))).toBe(true);
  });

  test("delete keeping .dds works on a SteamCMD mod too", async ({ app }) => {
    await linkSteamCmdMod(app);
    await ask(app, "inactive", "test.mod.cmd", "Delete keeping .dds…");
    await confirm(app, "Delete");
    await expect(app.page.getByText("Deleted 1 mod, keeping its .dds textures")).toBeVisible();
    expect(await exists(steamCmdFolder(app, "Textures", "keep.dds"))).toBe(true);
    expect(await exists(steamCmdFolder(app, "Defs"))).toBe(false);
  });

  test("convert to SteamCMD downloads the item and deletes the local copy", async ({ app }) => {
    await addLocalItem(app, "mover", "test.mod.mover", MOVE_ITEM);
    await ask(app, "inactive", "test.mod.mover", "Convert to SteamCMD…");
    await expect(app.page.getByText("Convert this mod to a SteamCMD mod?")).toBeVisible();
    await confirm(app, "Convert");

    await expect(steamCmdItem(app, MOVE_ITEM)).toHaveAttribute("data-state", "Downloaded");
    await expect(app.page.getByRole("button", { name: "Done" })).toBeVisible();
    expect(await steamCmdScript(app.sandbox)).toContain(
      `workshop_download_item 294100 ${MOVE_ITEM}`,
    );
    expect(await exists(modsFolder(app, MOVE_ITEM, "About", "About.xml"))).toBe(true);
    expect(await exists(modsFolder(app, "mover"))).toBe(false);
  });
});

test.describe("without SteamCMD", () => {
  test("convert to SteamCMD says it isn't installed and keeps the local mod", async ({ app }) => {
    await addLocalItem(app, "mover", "test.mod.mover", MOVE_ITEM);
    await ask(app, "inactive", "test.mod.mover", "Convert to SteamCMD…");
    await confirm(app, "Convert");
    await expect(app.page.getByText(/SteamCMD isn't installed/)).toBeVisible();
    expect(await exists(modsFolder(app, "mover", "About", "About.xml"))).toBe(true);
  });
});
