import { execFileSync } from "node:child_process";
import { access, copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds, modsConfigXml } from "./sandbox";
import { button, chooseMenuItem, listIds, modRow } from "./ui";

/** Where the Back up and Restore dialogs "pick" the file. */
const ARCHIVE = "instance-backup.zip";
test.use({ dialogFile: ARCHIVE });

const FOLDERS = /The folders of this instance/;
const COPY = /A copy of this instance/;

function instanceButton(app: App) {
  return app.page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("button", { name: "Instance", exact: true });
}

async function chooseInstanceItem(app: App, name: string | RegExp): Promise<void> {
  await expect(app.page.getByRole("menu")).toHaveCount(0);
  await instanceButton(app).click();
  await app.page.getByRole("menuitem", { name }).click();
}

/** Makes an instance through the dialog; the app switches to it. */
async function createInstance(app: App, name: string, start: RegExp = FOLDERS): Promise<void> {
  await chooseInstanceItem(app, "New instance…");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill(name);
  await dialog.getByRole("radio", { name: start }).check();
  await dialog.getByRole("button", { name: "Create" }).click();
  await expect(dialog).toBeHidden();
  await expect(instanceButton(app)).toContainText(name);
}

function instanceDir(app: App, id: string): string {
  return join(app.sandbox.configDir, `rimworld@${id}`);
}

async function readJson<T>(path: string): Promise<T> {
  return JSON.parse(await readFile(path, "utf8")) as T;
}

/** The mod ids the game's own ModsConfig.xml lists as active. */
async function gameActiveIds(app: App): Promise<string[]> {
  return activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"));
}

async function exists(path: string): Promise<boolean> {
  return access(path).then(
    () => true,
    () => false,
  );
}

test("the Default instance is the game's own folder and can't be renamed or deleted", async ({
  app,
}) => {
  await expect(instanceButton(app)).toContainText("Default");
  await instanceButton(app).click();
  await expect(app.page.getByRole("menuitem", { name: "Delete…" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await app.page.getByRole("menuitem", { name: "Edit…" }).click();
  const dialog = app.page.getByRole("dialog", { name: "Edit instance" });
  await expect(dialog.getByRole("textbox", { name: "Instance name" })).toBeDisabled();
  await expect(dialog.getByRole("button", { name: "Change cover" })).toBeEnabled();
  await dialog.getByRole("button", { name: "Save", exact: true }).click();
});

test("a new instance starts with the folders of the open one and its own settings", async ({
  app,
}) => {
  await writeFile(
    join(app.sandbox.configDir, "rimworld", "settings.json"),
    JSON.stringify({ game_dir: app.sandbox.gameDir, launch_args: "-vanilla" }),
    "utf8",
  );
  await createInstance(app, "Work setup");

  await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
  const own = await readJson<{ game_dir: string; launch_args: string }>(
    join(instanceDir(app, "work-setup"), "settings.json"),
  );
  expect(own).toMatchObject({ game_dir: app.sandbox.gameDir, launch_args: "" });
  const saved = await readJson<{ selected_game: string }>(join(app.sandbox.configDir, "app.json"));
  expect(saved.selected_game).toBe("rimworld@work-setup");
  await app.page.reload();
  await expect(instanceButton(app)).toContainText("Work setup");
  await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
});

test("cloning copies the settings and the files of the instance, but not the saves backups", async ({
  app,
}) => {
  const main = join(app.sandbox.configDir, "rimworld");
  await writeFile(
    join(main, "settings.json"),
    JSON.stringify({ game_dir: app.sandbox.gameDir, launch_args: "-vanilla" }),
    "utf8",
  );
  await mkdir(join(main, "history"), { recursive: true });
  await mkdir(join(main, "backups"), { recursive: true });
  await writeFile(join(main, "history", "1.json"), "[]", "utf8");
  await writeFile(join(main, "backups", "Saves.zip"), "zip", "utf8");

  await createInstance(app, "Copy", COPY);

  const copy = instanceDir(app, "copy");
  expect((await readJson<{ launch_args: string }>(join(copy, "settings.json"))).launch_args).toBe(
    "-vanilla",
  );
  expect(await exists(join(copy, "history", "1.json"))).toBe(true);
  expect(await exists(join(copy, "backups"))).toBe(false);
  expect(await exists(join(main, "backups", "Saves.zip"))).toBe(true);
});

test("changing the config folder keeps the instance's saved list", async ({ app }) => {
  const altConfig = join(app.sandbox.root, "alt-config");
  await mkdir(altConfig, { recursive: true });
  await writeFile(join(altConfig, "ModsConfig.xml"), modsConfigXml(["ludeon.rimworld"]), "utf8");
  await createInstance(app, "Alt");

  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  const section = dialog.getByRole("region", { name: "Config folder" });
  await section.getByRole("textbox", { name: "Config folder" }).fill(altConfig);
  await section.getByRole("button", { name: "Save config folder" }).click();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);

  await chooseInstanceItem(app, "Default");
  await expect(instanceButton(app)).toContainText("Default");
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);

  await chooseInstanceItem(app, "Alt");
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
});

test("instances sharing game folders preserve independent active lists and order", async ({
  app,
}) => {
  await createInstance(app, "Work");
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await button(app.page, "Save").click();
  const work = [...INITIAL_ACTIVE, "test.mod.oddcase"];
  await expect.poll(() => listIds(app.page, "active")).toEqual(work);
  await chooseInstanceItem(app, "Default");
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
  await button(app.page, "Save").click();
  await expect.poll(() => gameActiveIds(app)).toEqual(INITIAL_ACTIVE);
  await chooseInstanceItem(app, "Work");
  await expect.poll(() => listIds(app.page, "active")).toEqual(work);
  await button(app.page, "Save").click();
  await expect.poll(() => gameActiveIds(app)).toEqual(work);
  await chooseInstanceItem(app, "Default");
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
});

test("migration keeps the current list and announces the independent list once, only when folders are shared", async ({
  app,
}) => {
  const notice = app.page.getByText(/This instance now has its own mod list/);
  const marker = (dir: string) => join(dir, "independent-list-notice");
  const defaultDir = join(app.sandbox.configDir, "rimworld");
  await expect.poll(() => exists(join(defaultDir, "active-list.json"))).toBe(true);
  expect(await readJson(join(defaultDir, "active-list.json"))).toEqual({ ids: INITIAL_ACTIVE });
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
  await expect(notice).toHaveCount(0);
  expect(await exists(marker(defaultDir))).toBe(false);

  await createInstance(app, "Work");
  await expect(notice).toBeVisible();
  await expect.poll(() => exists(marker(instanceDir(app, "work")))).toBe(true);
  await chooseInstanceItem(app, "Default");
  await expect.poll(() => exists(marker(defaultDir))).toBe(true);

  await app.page.reload();
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
  await expect(notice).toHaveCount(0);
});

test("names are unique and renaming changes only the name", async ({ app }) => {
  await createInstance(app, "Work");

  await chooseInstanceItem(app, "New instance…");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill("work");
  await dialog.getByRole("button", { name: "Create" }).click();
  await expect(dialog).toContainText("already exists");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toBeHidden();

  await chooseInstanceItem(app, "Edit…");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill("Job");
  await dialog.getByRole("button", { name: "Save" }).click();
  await expect(dialog).toBeHidden();
  await expect(instanceButton(app)).toContainText("Job");
  const manifest = await readJson<{ name: string }>(
    join(instanceDir(app, "work"), "instance.json"),
  );
  expect(manifest.name).toBe("Job");
});

test("deleting asks first and never touches the Default instance or the game", async ({ app }) => {
  await createInstance(app, "Work");

  await chooseInstanceItem(app, "Delete…");
  const alert = app.page.getByRole("alertdialog");
  await expect(alert).toContainText("Delete Work?");
  await alert.getByRole("button", { name: "Cancel" }).click();
  await expect(alert).toBeHidden();
  expect(await exists(instanceDir(app, "work"))).toBe(true);

  await chooseInstanceItem(app, "Delete…");
  await alert.getByRole("button", { name: "Delete instance" }).click();
  await expect(instanceButton(app)).toContainText("Default");
  await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
  expect(await exists(instanceDir(app, "work"))).toBe(false);
  expect(await exists(join(app.sandbox.configDir, "rimworld", "settings.json"))).toBe(true);
  expect(await exists(join(app.sandbox.gameDir, "Mods"))).toBe(true);
});

test("an instance is backed up to a zip and restored from it", async ({ app }) => {
  await createInstance(app, "Work");
  const archive = join(app.sandbox.root, ARCHIVE);

  await chooseInstanceItem(app, "Back up…");
  await expect(app.page.getByText(/Backup saved to/)).toBeVisible();
  const tar = join(process.env.SystemRoot ?? "C:/Windows", "System32", "tar.exe");
  const entries = execFileSync(tar, ["-tf", archive], { encoding: "utf8" });
  expect(entries).toContain("instance.json");
  expect(entries).toContain("settings.json");

  await chooseInstanceItem(app, "Delete…");
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Delete instance" }).click();
  await expect(instanceButton(app)).toContainText("Default");

  await chooseInstanceItem(app, "Restore from backup…");
  await expect(instanceButton(app)).toContainText("Work");
  const restored = await readJson<{ game_dir: string }>(
    join(instanceDir(app, "work"), "settings.json"),
  );
  expect(restored.game_dir).toBe(app.sandbox.gameDir);
  await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
});

test("a file that isn't an instance backup is refused", async ({ app }) => {
  await writeFile(join(app.sandbox.root, ARCHIVE), "not a zip", "utf8");
  await chooseInstanceItem(app, "Restore from backup…");
  await expect(instanceButton(app)).toContainText("Default");
  await instanceButton(app).click();
  await expect(app.page.getByRole("menuitem")).toHaveCount(6);
});

test("cards can rename, export and delete an instance that is not open", async ({ app }) => {
  await createInstance(app, "Work");
  await chooseInstanceItem(app, "Default");
  await app.page
    .getByRole("navigation")
    .getByRole("button", { name: "RimWorld", exact: true })
    .click();
  await cardAction(app, "Work", "Edit…");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill("Job");
  await dialog.getByRole("button", { name: "Save", exact: true }).click();
  const job = app.page.getByRole("article", { name: "Job", exact: true });
  await expect(job).toBeVisible();
  await cardAction(app, "Job", "Back up…");
  await expect(app.page.getByText(/Backup saved to/)).toBeVisible();
  expect(await exists(join(app.sandbox.root, ARCHIVE))).toBe(true);
  await cardAction(app, "Job", "Delete…");
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Delete instance" }).click();
  await expect(job).toHaveCount(0);
  await expect(app.page.getByRole("article", { name: "Default", exact: true })).toBeVisible();
  expect(await exists(instanceDir(app, "work"))).toBe(false);
});

test("duplicating a card clones its source rather than the last open instance", async ({ app }) => {
  await createInstance(app, "Source");
  await writeFile(join(instanceDir(app, "source"), "notes.json"), JSON.stringify({ marker: true }));
  await chooseInstanceItem(app, "Default");
  await app.page
    .getByRole("navigation")
    .getByRole("button", { name: "RimWorld", exact: true })
    .click();
  await cardAction(app, "Source", "Duplicate");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill("Copy");
  await dialog.getByRole("button", { name: "Create", exact: true }).click();
  await expect(instanceButton(app)).toContainText("Copy");
  expect(await readJson(join(instanceDir(app, "copy"), "notes.json"))).toEqual({ marker: true });
});

async function cardAction(app: App, instance: string, action: string): Promise<void> {
  await app.page
    .getByRole("article", { name: instance, exact: true })
    .getByRole("button", { name: "More actions" })
    .click();
  await app.page.getByRole("menuitem", { name: action, exact: true }).click();
}

async function openLibrary(app: App): Promise<void> {
  await app.page
    .getByRole("navigation")
    .getByRole("button", { name: "RimWorld", exact: true })
    .click();
  await expect(app.page.getByRole("heading", { name: "RimWorld instances" })).toBeVisible();
}

async function cardNames(app: App): Promise<(string | null)[]> {
  return app.page
    .getByRole("article")
    .evaluateAll((cards) => cards.map((card) => card.getAttribute("aria-label")));
}

async function sortInstances(app: App, order: string): Promise<void> {
  await app.page.getByRole("combobox", { name: "Sort instances" }).click();
  await app.page.getByRole("option", { name: order, exact: true }).click();
}

test("search and automatic orders preserve manual order and remember the selected sort", async ({
  app,
}) => {
  await createInstance(app, "Zebra");
  await createInstance(app, "Alpha");
  const manual = ["rimworld@zebra", "rimworld", "rimworld@alpha"];
  await writeFile(
    join(app.sandbox.configDir, "rimworld", "instance-order.json"),
    JSON.stringify(manual),
  );
  await openLibrary(app);
  await expect.poll(() => cardNames(app)).toEqual(["Zebra", "Default", "Alpha"]);
  const search = app.page.getByRole("searchbox", { name: "Search instances" });
  await search.fill(" ALP ");
  await expect.poll(() => cardNames(app)).toEqual(["Alpha"]);
  await expect(app.page.getByRole("button", { name: "Reorder Alpha" })).toBeDisabled();
  await search.fill("no match");
  await expect(app.page.getByText("No matching instances")).toBeVisible();
  await search.fill("");
  await sortInstances(app, "Name");
  await expect.poll(() => cardNames(app)).toEqual(["Alpha", "Default", "Zebra"]);
  await expect(app.page.getByRole("button", { name: "Reorder Alpha" })).toBeDisabled();
  await app.page.reload();
  await openLibrary(app);
  await expect(app.page.getByRole("combobox", { name: "Sort instances" })).toContainText("Name");
  await expect.poll(() => cardNames(app)).toEqual(["Alpha", "Default", "Zebra"]);
  await sortInstances(app, "Manual");
  await expect.poll(() => cardNames(app)).toEqual(["Zebra", "Default", "Alpha"]);
  await expect(app.page.getByRole("button", { name: "Reorder Alpha" })).toBeEnabled();
  expect(await readJson(join(app.sandbox.configDir, "rimworld", "instance-order.json"))).toEqual(
    manual,
  );
});

type PlayHistory = { last_played: string | null; played_seconds: number; session: unknown };

test("playing the fake game accumulates sessions for its instance and updates Continue", async ({
  app,
}) => {
  await copyFile(process.execPath, join(app.sandbox.gameDir, "RimWorldWin64.exe"));
  await createInstance(app, "Played");
  await writeFile(
    join(instanceDir(app, "played"), "settings.json"),
    JSON.stringify({
      game_dir: app.sandbox.gameDir,
      launch_args: '-e "setTimeout(()=>{},2200)"',
    }),
  );
  const historyPath = join(instanceDir(app, "played"), "playtime.json");
  let previous = 0;
  for (let session = 0; session < 2; session++) {
    await button(app.page, "Play").click();
    await expect(app.page.getByText("Game launched")).toBeVisible();
    // The previous session is already closed, so wait for this one to end and be added.
    await expect
      .poll(async () => {
        const found = await readJson<PlayHistory>(historyPath);
        return found.session === null ? found.played_seconds : -1;
      })
      .toBeGreaterThan(previous);
    const history = await readJson<PlayHistory>(historyPath);
    expect(history.last_played).not.toBeNull();
    previous = history.played_seconds;
  }
  await openLibrary(app);
  await expect(app.page.getByRole("article", { name: "Played", exact: true })).toContainText(
    /Played .+ · .+min/,
  );
  await expect(app.page.getByRole("article", { name: "Default", exact: true })).toContainText(
    "Never played",
  );
  await sortInstances(app, "Last played");
  await expect.poll(() => cardNames(app)).toEqual(["Played", "Default"]);
  await app.page
    .getByRole("navigation")
    .getByRole("button", { name: "Games", exact: true })
    .click();
  const banner = app.page.getByRole("region", { name: "Continue" });
  await expect(banner.getByRole("heading", { name: "Played", exact: true })).toBeVisible();
  await expect(banner).toContainText("min");
});

for (const layout of ["Cards", "List"]) {
  test(`keyboard reordering in ${layout} persists in the library and instance selector`, async ({
    app,
  }) => {
    await createInstance(app, "Alpha");
    await createInstance(app, "Beta");
    await openLibrary(app);
    await app.page.getByRole("button", { name: layout, exact: true }).click();
    await expect.poll(() => cardNames(app)).toEqual(["Default", "Alpha", "Beta"]);
    await moveAlphaFirst(app);
    await expect.poll(() => cardNames(app)).toEqual(["Alpha", "Default", "Beta"]);
    await expect
      .poll(() => readJson(join(app.sandbox.configDir, "rimworld", "instance-order.json")))
      .toEqual(["rimworld@alpha", "rimworld", "rimworld@beta"]);
    await app.page
      .getByRole("navigation")
      .getByRole("button", { name: "Games", exact: true })
      .click();
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    await expect.poll(() => cardNames(app)).toEqual(["Alpha", "Default", "Beta"]);
    await app.page
      .getByRole("article", { name: "Default", exact: true })
      .getByRole("button", { name: "Open", exact: true })
      .click();
    await instanceButton(app).click();
    await expect
      .poll(async () => (await app.page.getByRole("menuitem").allTextContents()).slice(0, 3))
      .toEqual(["Alpha · 1.7", "Default · 1.7", "Beta · 1.7"]);
  });
}

async function moveAlphaFirst(app: App): Promise<void> {
  const handle = app.page.getByRole("button", { name: "Reorder Alpha", exact: true });
  const target = await app.page
    .getByRole("article", { name: "Default", exact: true })
    .boundingBox();
  const source = await app.page.getByRole("article", { name: "Alpha", exact: true }).boundingBox();
  if (!target || !source) throw new Error("Instance cards are not visible");
  await handle.focus();
  await handle.press("Space");
  await expect(handle).toHaveAttribute("aria-pressed", "true");
  await handle.press(
    Math.abs(source.x - target.x) > Math.abs(source.y - target.y) ? "ArrowLeft" : "ArrowUp",
  );
  await expect(app.page.getByText("Position 1 of 3.", { exact: true })).toBeAttached();
  await handle.press("Space");
}

test.describe("sharing an instance", () => {
  test.use({ rentry: "unused" });
  test("shares an unopened instance's saved active list and copies the link", async ({ app }) => {
    await createInstance(app, "Work");
    await chooseInstanceItem(app, "Default");
    const config = join(app.sandbox.root, "work-config");
    await mkdir(config, { recursive: true });
    await writeFile(
      join(config, "ModsConfig.xml"),
      modsConfigXml(["test.mod.oddcase", "test.mod.missing"]),
    );
    await writeFile(
      join(instanceDir(app, "work"), "settings.json"),
      JSON.stringify({ game_dir: app.sandbox.gameDir, config_dir: config }),
    );
    await writeFile(
      join(instanceDir(app, "work"), "active-list.json"),
      JSON.stringify({ ids: ["test.mod.oddcase", "test.mod.missing"] }),
    );
    await openLibrary(app);
    await app.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    await app.page
      .getByRole("article", { name: "Work", exact: true })
      .getByRole("button", { name: "Share", exact: true })
      .click();
    await app.page.getByRole("menuitem", { name: "Share on Rentry", exact: true }).click();
    const dialog = app.page.getByRole("dialog", { name: "Shared on Rentry" });
    await expect(dialog.getByTestId("shared-rentry-url")).toHaveValue("https://rentry.co/shared");
    await expect(dialog.getByRole("textbox", { name: "Edit code" })).toHaveValue("edit-123");
    await expect(app.page.getByText("Link copied", { exact: true })).toBeVisible();
    expect(await app.page.evaluate(() => navigator.clipboard.readText())).toBe(
      "https://rentry.co/shared",
    );
    expect(app.rentryServer?.uploads).toHaveLength(1);
    expect(app.rentryServer?.uploads[0]).toContain("{packageid: test.mod.oddcase}");
    expect(app.rentryServer?.uploads[0]).toContain("test.mod.missing");
    expect(app.rentryServer?.uploads[0]).not.toContain("{packageid: ludeon.rimworld}");
    await dialog.getByRole("button", { name: "Close", exact: true }).click();
    await expect(app.page.getByTestId("active-list")).toHaveCount(0);
    await expect(app.page.getByRole("heading", { name: "RimWorld instances" })).toBeVisible();
  });

  test("an undetected instance reports an error without uploading", async ({ app }) => {
    await createInstance(app, "Missing");
    await chooseInstanceItem(app, "Default");
    await writeFile(
      join(instanceDir(app, "missing"), "settings.json"),
      JSON.stringify({ game_dir: join(app.sandbox.root, "not-installed") }),
    );
    await openLibrary(app);
    await app.page
      .getByRole("article", { name: "Missing", exact: true })
      .getByRole("button", { name: "Share", exact: true })
      .click();
    await app.page.getByRole("menuitem", { name: "Share on Rentry", exact: true }).click();
    await expect(app.page.getByText(/Game not found/)).toBeVisible();
    expect(app.rentryServer?.uploads).toHaveLength(0);
    await expect(app.page.getByRole("dialog")).toHaveCount(0);
  });
});

const LIST_LINK =
  "# RimWorld mod list\n1. Core {packageid: ludeon.rimworld}\n2. Gone {packageid: test.mod.gone}";

/** Fills the New instance dialog to start from a list, and presses Create. */
async function createFromList(app: App, name: string, source: RegExp, text?: string) {
  await chooseInstanceItem(app, "New instance…");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill(name);
  await dialog.getByRole("radio", { name: /A list…/ }).check();
  await dialog.getByRole("radio", { name: source }).check();
  if (text !== undefined)
    await dialog.getByRole("textbox", { name: /^(List link|Collection)/ }).fill(text);
  await dialog.getByRole("button", { name: "Create" }).click();
}

async function ownList(app: App, id: string): Promise<string[]> {
  const saved = await readJson<{ ids: string[] }>(join(instanceDir(app, id), "active-list.json"));
  return saved.ids;
}

test.describe("an instance made from a list", () => {
  test.use({
    rentry: LIST_LINK,
    collections: [{ id: "9000", children: ["4001", "4002"] }],
    dialogFile: "list.xml",
  });

  test("a shared link becomes its list and offers the missing mods and sorting", async ({
    app,
  }) => {
    await createFromList(app, "From link", /Shared link/, "https://rentry.co/example");
    await expect(instanceButton(app)).toContainText("From link");
    await expect.poll(() => listIds(app.page, "active")).toEqual(["ludeon.rimworld"]);
    await expect(app.page.getByText("List imported — installed: 1, missing: 1.")).toBeVisible();
    const toast = app.page.locator("[data-sonner-toast]", { hasText: "List imported" });
    await expect(toast.getByRole("button", { name: "Missing mods" })).toBeVisible();
    await expect(toast.getByRole("button", { name: "Sort", exact: true })).toBeVisible();
    expect(await ownList(app, "from-link")).toEqual(["ludeon.rimworld", "test.mod.gone"]);
    await chooseInstanceItem(app, "Default");
    await expect.poll(() => listIds(app.page, "active")).not.toEqual(["ludeon.rimworld"]);
  });

  test("a Workshop collection maps its items through the catalog", async ({ app }) => {
    const dir = join(app.sandbox.configDir, "rimworld");
    await mkdir(dir, { recursive: true });
    await writeFile(
      join(dir, "catalog.json"),
      JSON.stringify({
        version: 1,
        database: {
          "4001": { name: "Odd Case", packageId: "test.mod.oddcase" },
          "4002": { name: "Gone", packageId: "test.mod.gone" },
        },
      }),
    );
    await createFromList(app, "From collection", /Steam Workshop collection/, "9000");
    await expect(instanceButton(app)).toContainText("From collection");
    await expect.poll(() => listIds(app.page, "active")).toEqual(["test.mod.oddcase"]);
    expect(await ownList(app, "from-collection")).toEqual(["test.mod.oddcase", "test.mod.gone"]);
  });

  test("a list file and a saved game are read from the picked path", async ({ app }) => {
    const path = join(app.sandbox.root, "list.xml");
    await writeFile(path, modsConfigXml(["ludeon.rimworld", "test.mod.oddcase"]), "utf8");
    await createFromList(app, "From file", /List file/);
    await expect(instanceButton(app)).toContainText("From file");
    await expect
      .poll(() => listIds(app.page, "active"))
      .toEqual(["ludeon.rimworld", "test.mod.oddcase"]);

    const save =
      "<savegame><meta><modIds><li>test.mod.oddcase</li><li>ludeon.rimworld</li></modIds></meta></savegame>";
    await writeFile(path, save, "utf8");
    await createFromList(app, "From save", /Saved game/);
    await expect(instanceButton(app)).toContainText("From save");
    await expect
      .poll(() => listIds(app.page, "active"))
      .toEqual(["test.mod.oddcase", "ludeon.rimworld"]);
  });

  test("a link that can't be read reports the error and leaves no instance", async ({ app }) => {
    await createFromList(app, "Broken", /Shared link/, "not a link");
    const dialog = app.page.getByRole("dialog");
    await expect(dialog.getByText(/Invalid list URL/)).toBeVisible();
    expect(await exists(instanceDir(app, "broken"))).toBe(false);
    await dialog.getByRole("button", { name: "Cancel" }).click();
    // The open dialog hides the navigation from the accessibility tree.
    await expect(instanceButton(app)).toContainText("Default");
    await instanceButton(app).click();
    await expect(app.page.getByRole("menuitem", { name: "Broken" })).toHaveCount(0);
  });

  test("an inaccessible collection leaves no instance either", async ({ app }) => {
    await createFromList(app, "No collection", /Steam Workshop collection/, "123456");
    const dialog = app.page.getByRole("dialog");
    await expect(dialog.getByText(/collection unavailable/i)).toBeVisible();
    expect(await exists(instanceDir(app, "no-collection"))).toBe(false);
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(instanceButton(app)).toContainText("Default");
  });
});
