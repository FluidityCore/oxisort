import { cp, mkdir, mkdtemp, readFile, readdir, rm, utimes, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { FIXTURE_LIBRARY } from "./paths";

/** Active list written to the sandbox's ModsConfig.xml, deliberately unsorted. */
export const INITIAL_ACTIVE = [
  "ludeon.rimworld",
  "test.mod.a",
  "test.mod.workshop",
  "ludeon.rimworld.biotech",
];

export type Sandbox = {
  root: string;
  gameDir: string;
  /** Oxisort's own settings folder (`OXISORT_CONFIG_DIR`). */
  configDir: string;
  /** Fake user home (`OXISORT_HOME`), holding the game's Config folder. */
  homeDir: string;
  modsConfigPath: string;
  /** File that receives the URLs the app would open (`OXISORT_OPEN_URL_LOG`). */
  openUrlLog: string;
  /** The game's Config folder, holding `modsConfigPath` and the files Troubleshooting resets. */
  configFolder: string;
  /** The game's log folder, next to the Config folder. */
  logDir: string;
};

/** Written to the sandbox's Player.log: an exception, a warning and ordinary lines. */
export const PLAYER_LOG = [
  "Initialized engine version: 6000.0.0f1",
  "Loading mod test.mod.a",
  "NullReferenceException: Object reference not set to an instance of an object",
  "  at Test.Mod.Patch.Run () [0x00000] in <filename unknown>:0",
  "Warning: texture is not a power of two",
  "Done loading",
].join("\n");

/** Small stand-ins for the files the game and mods keep in the Config folder. */
export const CONFIG_FILES = {
  mods: ["Mod_TestMod_Settings.xml", "Mod_Other_Settings.xml"],
  game: ["Prefs.xml", "KeyPrefs.xml"],
};

/** When Steam last updated each fixture Workshop mod, as in the sandbox's .acf. */
export const WORKSHOP_UPDATED = {
  "1000000001": 1_600_000_000,
  "1000000002": 1_700_000_000,
};

/** Folders of the fixture mod `test.mod.a` (local copy and Workshop copy), aged by `createSandbox`. */
const OLD_MOD_FOLDERS = [
  ["common", "RimWorld", "Mods", "test-mod-a"],
  ["workshop", "content", "294100", "1000000002"],
];

/** How long ago `test.mod.a`'s files were last modified; the other mods' were just copied. */
export const OLD_MOD_AGE_DAYS = 30;

const BOM = String.fromCharCode(0xfeff);

/** Steam's record of the installed Workshop items, next to the Workshop content folder. */
export function workshopAcf(updated: Record<string, number>): string {
  const item = (id: string, time: number) =>
    `\t\t"${id}"\n\t\t{\n\t\t\t"size"\t\t"1024"\n\t\t\t"timeupdated"\t\t"${time}"\n\t\t}`;
  const items = Object.entries(updated).map(([id, time]) => item(id, time));
  return `"AppWorkshop"\n{\n\t"appid"\t\t"294100"\n\t"WorkshopItemsInstalled"\n\t{\n${items.join("\n")}\n\t}\n}\n`;
}

/** The file RimWorld writes on Windows: UTF-8 BOM and CRLF line endings. */
export function modsConfigXml(active: string[]): string {
  const lines = [
    '<?xml version="1.0" encoding="utf-8"?>',
    "<ModsConfigData>",
    "  <version>1.7.9999 rev1</version>",
    "  <activeMods>",
    ...active.map((id) => `    <li>${id}</li>`),
    "  </activeMods>",
    "  <knownExpansions>",
    "    <li>ludeon.rimworld.biotech</li>",
    "  </knownExpansions>",
    "</ModsConfigData>",
  ];
  return `${BOM}${lines.join("\r\n")}\r\n`;
}

/**
 * A throwaway copy of the fixture install, its settings and a ModsConfig.xml.
 * `communityRules` is written as the cached community rules database and
 * `appSettings` as the app-wide `app.json`, which keeps the interface in English
 * (whatever the machine's language) unless `appSettings` says otherwise.
 */
export async function createSandbox(
  communityRules: unknown = null,
  appSettings: unknown = null,
): Promise<Sandbox> {
  const root = await mkdtemp(join(tmpdir(), "oxisort-e2e-"));
  await cp(FIXTURE_LIBRARY, join(root, "steam-library"), { recursive: true });
  const gameDir = join(root, "steam-library", "steamapps", "common", "RimWorld");
  await writeFile(
    join(root, "steam-library", "steamapps", "workshop", "appworkshop_294100.acf"),
    workshopAcf(WORKSHOP_UPDATED),
    "utf8",
  );

  // Copying keeps the fixture's modification times on Windows, i.e. the checkout's age.
  const library = join(root, "steam-library");
  await setFilesTime(library, new Date());
  const old = new Date(Date.now() - OLD_MOD_AGE_DAYS * 24 * 60 * 60 * 1000);
  for (const folder of OLD_MOD_FOLDERS) {
    await setFilesTime(join(root, "steam-library", "steamapps", ...folder), old);
  }

  const configDir = join(root, "oxisort");
  await writeJson(join(configDir, "rimworld", "settings.json"), { game_dir: gameDir });
  if (communityRules !== null) {
    await writeJson(join(configDir, "rimworld", "community-rules.json"), communityRules);
  }

  await writeJson(join(configDir, "app.json"), { language: "en", ...(appSettings ?? {}) });

  const homeDir = join(root, "home");
  const logDir = join(
    homeDir,
    "AppData",
    "LocalLow",
    "Ludeon Studios",
    "RimWorld by Ludeon Studios",
  );
  const configFolder = join(logDir, "Config");
  const modsConfigPath = join(configFolder, "ModsConfig.xml");
  await mkdir(configFolder, { recursive: true });
  await writeFile(modsConfigPath, modsConfigXml(INITIAL_ACTIVE), "utf8");
  await writeLogsAndConfigFiles(logDir, configFolder);
  const openUrlLog = join(root, "opened-urls.log");
  return { root, gameDir, configDir, homeDir, modsConfigPath, openUrlLog, configFolder, logDir };
}

async function writeLogsAndConfigFiles(logDir: string, configFolder: string): Promise<void> {
  await writeFile(join(logDir, "Player.log"), PLAYER_LOG, "utf8");
  const older = new Date(Date.now() - 60 * 60 * 1000);
  const previous = join(logDir, "Player-prev.log");
  await writeFile(previous, "Previous session\nAll quiet\n", "utf8");
  await utimes(previous, older, older);
  for (const name of [...CONFIG_FILES.mods, ...CONFIG_FILES.game]) {
    await writeFile(join(configFolder, name), "<settings />", "utf8");
  }
}

/** Sets the modification time of every file under `dir`. */
async function setFilesTime(dir: string, time: Date): Promise<void> {
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) await setFilesTime(path, time);
    else await utimes(path, time, time);
  }
}

export async function removeSandbox(sandbox: Sandbox): Promise<void> {
  // WebView2 helper processes can hold files for a moment after exit.
  await rm(sandbox.root, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
}

async function writeJson(path: string, value: unknown): Promise<void> {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, JSON.stringify(value), "utf8");
}

export type GameSettings = {
  game_dir: string | null;
  launch_via_steam: boolean;
  launch_args: string;
  community_rules_source?: { kind: string; value?: string };
  catalog_source?: { kind: string; value?: string };
  skip_dependency_review?: boolean;
  ignore_alternative_dependencies?: boolean;
  review_integrity_after_scan?: boolean;
  ignored_unreadable?: string[];
  compare_last_save?: boolean;
  recent_update_days?: number | null;
  backup_saves?: boolean;
  backup_saves_count?: number | null;
  backup_saves_keep?: number | null;
  hide_load_times?: boolean;
};

export async function readSettings(sandbox: Sandbox): Promise<GameSettings> {
  const text = await readFile(join(sandbox.configDir, "rimworld", "settings.json"), "utf8");
  return JSON.parse(text) as GameSettings;
}

/** URLs the app would have opened, in order; none if it never tried. */
export async function openedUrls(sandbox: Sandbox): Promise<string[]> {
  const text = await readFile(sandbox.openUrlLog, "utf8").catch(() => "");
  return text.split("\n").filter((line) => line !== "");
}

/** Rewrites Steam's record of the installed Workshop items; rescan for the app to notice. */
export async function setWorkshopUpdated(
  sandbox: Sandbox,
  updated: Record<string, number>,
): Promise<void> {
  const file = join(
    sandbox.root,
    "steam-library",
    "steamapps",
    "workshop",
    "appworkshop_294100.acf",
  );
  await writeFile(file, workshopAcf(updated), "utf8");
}

/** Ids inside `<activeMods>`, in order. */
export function activeIds(xml: string): string[] {
  const block = /<activeMods>([\s\S]*?)<\/activeMods>/.exec(xml)?.[1] ?? "";
  return [...block.matchAll(/<li>(.*?)<\/li>/g)].map((match) => match[1]);
}

export async function backups(sandbox: Sandbox): Promise<string[]> {
  const files = await readdir(dirname(sandbox.modsConfigPath));
  return files.filter((name) => name.startsWith("ModsConfig.xml.") && name.endsWith(".bak"));
}

/** Adds a mod folder to the sandbox's game install, requiring `dependency` if given. */
export async function addMod(
  sandbox: Sandbox,
  folder: string,
  mod: {
    name: string;
    packageId: string;
    dependency?: string;
    description?: string;
    /** Raw `<descriptionsByVersion>` children, e.g. `<v1.7>Text</v1.7>`. */
    descriptionsByVersion?: string;
    url?: string;
    /** Game versions the mod declares; defaults to the fixture game's 1.7. */
    supportedVersions?: string[];
  },
): Promise<void> {
  const dependencies = mod.dependency
    ? `<modDependencies><li><packageId>${mod.dependency}</packageId></li></modDependencies>`
    : "";
  const about = `<?xml version="1.0" encoding="utf-8"?>
<ModMetaData>
  <name>${mod.name}</name>
  <packageId>${mod.packageId}</packageId>
  <supportedVersions>${(mod.supportedVersions ?? ["1.7"]).map((version) => `<li>${version}</li>`).join("")}</supportedVersions>
  ${dependencies}
  ${mod.description ? `<description>${mod.description}</description>` : ""}
  ${mod.descriptionsByVersion ? `<descriptionsByVersion>${mod.descriptionsByVersion}</descriptionsByVersion>` : ""}
  ${mod.url ? `<url>${mod.url}</url>` : ""}
</ModMetaData>
`;
  const aboutPath = join(sandbox.gameDir, "Mods", folder, "About", "About.xml");
  await mkdir(dirname(aboutPath), { recursive: true });
  await writeFile(aboutPath, about, "utf8");
}

/** The game's saves folder, next to its Config folder. */
export function savesDir(sandbox: Sandbox): string {
  return join(sandbox.logDir, "Saves");
}

/**
 * Writes a saved game that lists `ids` as its mods, last modified `ageSeconds`
 * ago, and returns its path.
 */
export async function writeSave(
  sandbox: Sandbox,
  name: string,
  ids: string[],
  ageSeconds = 0,
): Promise<string> {
  const items = ids.map((id) => `<li>${id}</li>`).join("");
  const xml = `<?xml version="1.0" encoding="utf-8"?>
<savegame><meta><gameVersion>1.7.9999 rev1</gameVersion><modIds>${items}</modIds></meta></savegame>
`;
  const path = join(savesDir(sandbox), name);
  await mkdir(savesDir(sandbox), { recursive: true });
  await writeFile(path, xml, "utf8");
  const time = new Date(Date.now() - ageSeconds * 1000);
  await utimes(path, time, time);
  return path;
}

/** Writes `files` (relative to the sandbox root, with `/` separators) before the app starts. */
export async function writeFiles(sandbox: Sandbox, files: Record<string, string>): Promise<void> {
  for (const [relative, content] of Object.entries(files)) {
    const path = join(sandbox.root, ...relative.split("/"));
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, content, "utf8");
  }
}

/**
 * Writes the report the Loading Progress mod leaves next to the Config folder:
 * how many milliseconds each mod (by package id) took to load.
 */
export async function writeStartupImpact(
  sandbox: Sandbox,
  times: Record<string, number>,
): Promise<void> {
  const mods = Object.entries(times).map(
    ([id, ms]) =>
      `<li><modName>${id}</modName><modPackageId>${id}</modPackageId><totalImpact>${ms}</totalImpact></li>`,
  );
  const xml = `<?xml version="1.0" encoding="utf-8"?>
<StartupImpactSession><sessionData><loadingTime>9000</loadingTime><mods>${mods.join("")}</mods></sessionData></StartupImpactSession>`;
  await writeFile(join(sandbox.logDir, "StartupImpactData.xml"), xml, "utf8");
}
