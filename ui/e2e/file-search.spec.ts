import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

import type { Locator } from "@playwright/test";

import { expect, test, type App } from "./app";
import { openedUrls } from "./sandbox";
import { chooseMenuItem } from "./ui";

const THINGS = "<defs>\n  <ThingDef>\n    <defName>OxiGun</defName>\n  </ThingDef>\n</defs>";

/** Writes `file` inside a folder of the sandbox's game Mods folder. */
async function writeInMod(app: App, folder: string, file: string, text: string): Promise<void> {
  const path = join(app.sandbox.gameDir, "Mods", folder, file);
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, text, "utf8");
}

async function openSearch(app: App): Promise<Locator> {
  await chooseMenuItem(app.page, "Tools", "Search in files…");
  const dialog = app.page.getByRole("dialog", { name: "Search in files" });
  await expect(dialog).toBeVisible();
  return dialog;
}

/** Types `text` and searches, then waits for the search to end. */
async function search(dialog: Locator, text: string): Promise<void> {
  await dialog.getByLabel("Text to search for").fill(text);
  await dialog.getByRole("button", { name: "Search", exact: true }).click();
  await expect(dialog.getByRole("button", { name: "Search", exact: true })).toBeVisible();
  await expect(dialog.getByRole("status")).not.toContainText("Searching");
}

function hits(dialog: Locator): Locator {
  return dialog.getByTestId("search-hit");
}

/** The files of the hits, as `file:line`, in the order shown. */
function hitFiles(dialog: Locator): Promise<string[]> {
  return hits(dialog).evaluateAll((rows) =>
    rows.map((row) => `${(row as HTMLElement).dataset.file}:${(row as HTMLElement).dataset.line}`),
  );
}

test("finds the text in a mod's files and shows the mod, file, line and text", async ({ app }) => {
  await writeInMod(app, "test-mod-a", "Defs/Things.xml", THINGS);
  const dialog = await openSearch(app);
  await search(dialog, "oxigun");

  await expect(hits(dialog)).toHaveCount(1);
  await expect(hits(dialog)).toContainText("Test Mod A");
  await expect(hits(dialog)).toContainText("Defs/Things.xml:3");
  await expect(hits(dialog)).toContainText("<defName>OxiGun</defName>");
  await expect(dialog.getByRole("status")).toContainText("1 match in");
});

test("only the folders of scanned mods are searched", async ({ app }) => {
  await writeInMod(app, "test-mod-a", "Defs/a.xml", "<a>ScannedMarker</a>");
  // A folder without an About.xml isn't a mod: the scan skips it.
  await writeInMod(app, "no-about", "Defs/a.xml", "<a>ScannedMarker</a>");
  const dialog = await openSearch(app);
  await search(dialog, "ScannedMarker");

  await expect(hits(dialog)).toHaveCount(1);
  await expect(hits(dialog)).toContainText("Test Mod A");
});

test("searches the active mods, the inactive mods or all of them", async ({ app }) => {
  await writeInMod(app, "test-mod-a", "Defs/s.xml", "<s>ScopeMarker</s>");
  await writeInMod(app, "odd-case", "Defs/s.xml", "<s>ScopeMarker</s>");
  const dialog = await openSearch(app);

  await search(dialog, "ScopeMarker");
  await expect(hits(dialog)).toHaveCount(2);

  await dialog.getByRole("radio", { name: "Active mods", exact: true }).check();
  await search(dialog, "ScopeMarker");
  await expect(hits(dialog)).toHaveCount(1);
  await expect(hits(dialog)).toContainText("Test Mod A");

  await dialog.getByRole("radio", { name: "Inactive mods", exact: true }).check();
  await search(dialog, "ScopeMarker");
  await expect(hits(dialog)).toHaveCount(1);
  await expect(hits(dialog)).toContainText("Odd Case");
});

test("searches the game's config folder", async ({ app }) => {
  await writeFile(join(app.sandbox.configFolder, "Notes.xml"), "<a>ConfigMarker</a>", "utf8");
  await writeInMod(app, "test-mod-a", "Defs/c.xml", "<a>ConfigMarker</a>");
  const dialog = await openSearch(app);

  await dialog.getByRole("radio", { name: "Game config folder" }).check();
  await search(dialog, "ConfigMarker");
  await expect(hits(dialog)).toHaveCount(1);
  await expect(hits(dialog)).toContainText("Game config");
  expect(await hitFiles(dialog)).toEqual(["Notes.xml:1"]);
});

test("each option decides which files are searched", async ({ app }) => {
  const files = [
    "Defs/f.xml",
    "Languages/English/f.xml",
    "Textures/f.xml",
    ".git/f.xml",
    "Source/f.cs",
    "notes.txt",
  ];
  for (const file of files) await writeInMod(app, "test-mod-a", file, "<f>FilterMarker</f>");
  const dialog = await openSearch(app);
  const found = async () => {
    await search(dialog, "FilterMarker");
    return (await hitFiles(dialog)).map((hit) => hit.replace(/:1$/, "")).sort();
  };

  expect(await found()).toEqual(["Defs/f.xml"]);

  await dialog.getByRole("checkbox", { name: "Skip translations" }).click();
  expect(await found()).toEqual(["Defs/f.xml", "Languages/English/f.xml"]);

  await dialog.getByRole("checkbox", { name: "Skip Textures" }).click();
  await dialog.getByRole("checkbox", { name: "Skip .git" }).click();
  expect(await found()).toEqual([
    ".git/f.xml",
    "Defs/f.xml",
    "Languages/English/f.xml",
    "Textures/f.xml",
  ]);

  await dialog.getByRole("checkbox", { name: ".xml files only" }).click();
  expect(await found()).toEqual([
    ".git/f.xml",
    "Defs/f.xml",
    "Languages/English/f.xml",
    "Textures/f.xml",
    "notes.txt",
  ]);

  await dialog.getByRole("checkbox", { name: "Skip Source" }).click();
  expect(await found()).toEqual([...files].sort());
});

test("match case and regular expressions change what is found", async ({ app }) => {
  await writeInMod(app, "test-mod-a", "Defs/c.xml", "ZetaCase\nzetacase\nZETACASE");
  const dialog = await openSearch(app);

  await search(dialog, "zetacase");
  expect(await hitFiles(dialog)).toEqual(["Defs/c.xml:1", "Defs/c.xml:2", "Defs/c.xml:3"]);

  await dialog.getByRole("checkbox", { name: "Match case" }).click();
  await search(dialog, "zetacase");
  expect(await hitFiles(dialog)).toEqual(["Defs/c.xml:2"]);

  await dialog.getByRole("checkbox", { name: "Regular expression" }).click();
  await search(dialog, "^Z[A-Z]+$");
  expect(await hitFiles(dialog)).toEqual(["Defs/c.xml:3"]);
});

test("an invalid regular expression is reported and the search stays idle", async ({ app }) => {
  const dialog = await openSearch(app);
  await dialog.getByRole("checkbox", { name: "Regular expression" }).click();
  await dialog.getByLabel("Text to search for").fill("(");
  await dialog.getByRole("button", { name: "Search", exact: true }).click();

  await expect(app.page.getByText(/Invalid regular expression/)).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Search", exact: true })).toBeVisible();
  await expect(hits(dialog)).toHaveCount(0);
});

test("a long search can be stopped and the next one starts clean", async ({ app }) => {
  await writeInMod(app, "test-mod-a", "Defs/Things.xml", THINGS);
  // Enough lines to read that the search is still going when Stop is clicked.
  const filler = "<a/>\n".repeat(1_000_000);
  for (let index = 0; index < 30; index++) {
    await writeInMod(app, "test-mod-a", `bulk/${index}.xml`, filler);
  }
  const dialog = await openSearch(app);
  await dialog.getByLabel("Text to search for").fill("NothingMatchesThis");
  await dialog.getByRole("button", { name: "Search", exact: true }).click();
  await dialog.getByRole("button", { name: "Stop" }).click();

  await expect(dialog.getByRole("button", { name: "Search", exact: true })).toBeVisible();
  await expect(dialog.getByRole("status")).toContainText(/Search stopped|0 matches in/);

  await search(dialog, "OxiGun");
  await expect(hits(dialog)).toHaveCount(1);
  await expect(dialog.getByRole("status")).toContainText("1 match in");
});

test("a hit can be opened, shown in its folder and have its path copied", async ({ app }) => {
  await app.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await writeInMod(app, "test-mod-a", "Defs/Things.xml", THINGS);
  const dialog = await openSearch(app);
  await search(dialog, "OxiGun");
  const file = join("Mods", "test-mod-a", "Defs", "Things.xml");

  await dialog.getByRole("button", { name: "Open file" }).click();
  await expect
    .poll(() => openedUrls(app.sandbox))
    .toContainEqual(expect.stringMatching(/Things\.xml$/));
  await dialog.getByRole("button", { name: "Show in folder" }).click();
  await expect
    .poll(() => openedUrls(app.sandbox))
    .toContainEqual(expect.stringMatching(/^reveal .*/));
  const opened = await openedUrls(app.sandbox);
  expect(opened.every((line) => line.endsWith(file))).toBe(true);

  await dialog.getByRole("button", { name: "Copy path" }).click();
  await expect(app.page.getByText("Copied Defs/Things.xml to the clipboard")).toBeVisible();
  const copied = await app.page.evaluate(() => navigator.clipboard.readText());
  expect(copied.endsWith(file)).toBe(true);
  expect(copied).toBe(opened[0]);
});
