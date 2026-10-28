import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { addMod, type Sandbox } from "./sandbox";

/** One item of a fixture `appworkshop_294100.acf`. */
type AcfItem = { id: string; size: number; updated: number; touched?: number };

/** Mod installed from Steam's Workshop (see the fixture library): active, 1000000001's. */
export const STEAM_ITEM = "1000000001";
/** The SteamCMD item that is linked into the game's Mods folder. */
export const CMD_ITEM = "2000000001";
export const CMD_MOD_ID = "test.mod.cmd";
/** Written as a mod name that needs quoting in CSV. */
export const CMD_MOD_NAME = 'Cmd, "Quoted" Mod';

export const STEAM_UPDATED = 1_700_000_000;
export const STEAM_SIZE = 1_500_000;

/** The `.acf` Steam and SteamCMD write: installed items, and their details with `timetouched`. */
export function acfText(items: AcfItem[]): string {
  const installed = items.map(
    (item) =>
      `\t\t"${item.id}"\n\t\t{\n\t\t\t"size"\t\t"${item.size}"\n\t\t\t"timeupdated"\t\t"${item.updated}"\n\t\t}`,
  );
  const details = items
    .filter((item) => item.touched !== undefined)
    .map((item) => `\t\t"${item.id}"\n\t\t{\n\t\t\t"timetouched"\t\t"${item.touched}"\n\t\t}`);
  return [
    '"AppWorkshop"\n{\n\t"appid"\t\t"294100"',
    `\t"WorkshopItemsInstalled"\n\t{\n${installed.join("\n")}\n\t}`,
    `\t"WorkshopItemDetails"\n\t{\n${details.join("\n")}\n\t}\n}\n`,
  ].join("\n");
}

const STEAM_ITEMS: AcfItem[] = [
  { id: STEAM_ITEM, size: STEAM_SIZE, updated: STEAM_UPDATED, touched: 1_700_000_100 },
  { id: "3333333333", size: 2048, updated: 1_600_000_000 },
];

const CMD_ITEMS: AcfItem[] = [
  { id: CMD_ITEM, size: 4096, updated: 1_650_000_000, touched: 1_650_000_100 },
  { id: "2000000002", size: 10, updated: 1_650_000_001 },
];

/**
 * Writes Steam's and SteamCMD's `.acf` files, and links one SteamCMD item into
 * the game's Mods folder the way a download does (a folder named by its id, with
 * `PublishedFileId.txt`). Rescan for the app to notice.
 */
export async function writeAcfFixtures(sandbox: Sandbox): Promise<void> {
  const steamAcf = join(
    sandbox.root,
    "steam-library",
    "steamapps",
    "workshop",
    "appworkshop_294100.acf",
  );
  await writeFile(steamAcf, acfText(STEAM_ITEMS), "utf8");
  const cmdWorkshop = join(sandbox.configDir, "steamcmd", "steam", "steamapps", "workshop");
  await mkdir(cmdWorkshop, { recursive: true });
  await writeFile(join(cmdWorkshop, "appworkshop_294100.acf"), acfText(CMD_ITEMS), "utf8");
  await addMod(sandbox, CMD_ITEM, {
    name: CMD_MOD_NAME.replaceAll('"', "&quot;"),
    packageId: CMD_MOD_ID,
  });
  await writeFile(
    join(sandbox.gameDir, "Mods", CMD_ITEM, "About", "PublishedFileId.txt"),
    CMD_ITEM,
    "utf8",
  );
}
