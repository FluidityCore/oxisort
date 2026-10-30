import { execFileSync } from "node:child_process";
import { copyFile, mkdir, readFile, readdir, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { openedUrls, readSettings, writeSave } from "./sandbox";
import { button, chooseMenuItem, settingsTab } from "./ui";

/** A harmless Windows program standing in for the game: it prints and exits. */
async function installFakeGame(app: App): Promise<void> {
  const standIn = join(process.env.SystemRoot ?? "C:/Windows", "System32", "hostname.exe");
  await copyFile(standIn, join(app.sandbox.gameDir, "RimWorldWin64.exe"));
}

const today = () => new Date().toISOString().slice(0, 10);

function backupsDir(app: App): string {
  return join(app.sandbox.configDir, "rimworld", "backups");
}

async function backupNames(app: App): Promise<string[]> {
  return (await readdir(backupsDir(app)).catch(() => [])).sort();
}

/** Entries of a zip, listed with the system's bsdtar like the app does. */
function zipEntries(path: string): string[] {
  const tar = join(process.env.SystemRoot ?? "C:/Windows", "System32", "tar.exe");
  const listing = execFileSync(tar, ["-tf", path], { encoding: "utf8" });
  return listing.split(/\r?\n/).filter((line) => line !== "");
}

/** Writes backups of the given days, so there is something to retire. */
async function writeOldBackups(app: App, days: string[]): Promise<void> {
  await mkdir(backupsDir(app), { recursive: true });
  for (const day of days) {
    await writeFile(join(backupsDir(app), `Saves_${day}.zip`), `old ${day}`, "utf8");
  }
}

type Choice = { saves?: number; keep?: number };

/** Turns the backup on in Settings, optionally with the number of saves and of backups to keep. */
async function enableBackup(app: App, choice: Choice = {}): Promise<void> {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  const dialog = app.page.getByRole("dialog");
  const enable = dialog.getByRole("checkbox", { name: /Back up the saves/ });
  await enable.click();
  await expect.poll(async () => (await readSettings(app.sandbox)).backup_saves).toBe(true);
  const fields = [
    ["Newest saves to back up", choice.saves],
    ["Backups to keep", choice.keep],
  ] as const;
  for (const [name, value] of fields) {
    if (value === undefined) continue;
    const field = dialog.getByRole("spinbutton", { name });
    await field.fill(String(value));
    await field.blur();
  }
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

async function play(app: App): Promise<void> {
  await button(app.page, "Play").click();
  await expect(app.page.getByText("Game launched")).toBeVisible();
}

test("nothing is backed up until the setting is on", async ({ app }) => {
  await installFakeGame(app);
  await writeSave(app.sandbox, "colony.rws", ["ludeon.rimworld"]);
  await play(app);
  await app.page.waitForTimeout(500);
  expect(await backupNames(app)).toEqual([]);
});

test("the first launch of the day zips the newest saves", async ({ app }) => {
  await installFakeGame(app);
  await writeSave(app.sandbox, "oldest.rws", ["ludeon.rimworld"], 900);
  await writeSave(app.sandbox, "middle.rws", ["ludeon.rimworld"], 300);
  await writeSave(app.sandbox, "newest.rws", ["ludeon.rimworld"], 10);
  await enableBackup(app, { saves: 2 });
  await expect.poll(async () => (await readSettings(app.sandbox)).backup_saves_count).toBe(2);

  await play(app);

  const zip = join(backupsDir(app), `Saves_${today()}.zip`);
  await expect.poll(() => backupNames(app)).toEqual([`Saves_${today()}.zip`]);
  expect(zipEntries(zip).sort()).toEqual(["middle.rws", "newest.rws"]);
});

test("a day that already has a backup is not backed up again", async ({ app }) => {
  await installFakeGame(app);
  await writeSave(app.sandbox, "colony.rws", ["ludeon.rimworld"]);
  await writeOldBackups(app, [today()]);
  const marker = join(backupsDir(app), `Saves_${today()}.zip`);
  const before = (await stat(marker)).mtimeMs;
  await enableBackup(app);

  await play(app);
  await app.page.waitForTimeout(1500);

  expect(await backupNames(app)).toEqual([`Saves_${today()}.zip`]);
  expect(await readFile(marker, "utf8")).toBe(`old ${today()}`);
  expect((await stat(marker)).mtimeMs).toBe(before);
});

test("retention deletes the oldest backups beyond the ones to keep", async ({ app }) => {
  await installFakeGame(app);
  await writeSave(app.sandbox, "colony.rws", ["ludeon.rimworld"]);
  const days = ["2020-01-01", "2020-01-02", "2020-01-03", "2020-01-04"];
  await writeOldBackups(app, days);
  await writeFile(join(backupsDir(app), "notes.txt"), "mine", "utf8");
  await enableBackup(app, { keep: 2 });
  await expect.poll(async () => (await readSettings(app.sandbox)).backup_saves_keep).toBe(2);

  await play(app);

  await expect
    .poll(() => backupNames(app))
    .toEqual(["Saves_2020-01-04.zip", `Saves_${today()}.zip`, "notes.txt"]);
});

test("a game without saves launches and makes no backup", async ({ app }) => {
  await installFakeGame(app);
  await enableBackup(app);

  await play(app);
  await app.page.waitForTimeout(500);

  expect(await backupNames(app)).toEqual([]);
});

test("Open backups folder opens the folder, creating it", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  await app.page.getByRole("dialog").getByRole("button", { name: "Open backups folder" }).click();

  await expect.poll(() => openedUrls(app.sandbox)).toEqual([backupsDir(app)]);
  expect(await backupNames(app)).toEqual([]);
});

test("the numbers stay within what the backup supports", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  const dialog = app.page.getByRole("dialog");
  const saves = dialog.getByRole("spinbutton", { name: "Newest saves to back up" });
  await saves.fill("5000");
  await saves.blur();

  await expect.poll(async () => (await readSettings(app.sandbox)).backup_saves_count).toBe(200);
  await expect(saves).toHaveValue("200");
});
