import { copyFile, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, chooseMenuItem, listIds, menuItem, modRow, openLogTab } from "./ui";

const USER_DIR = "home/Zomboid";
const SERVER_INI = `${USER_DIR}/Server/test.ini`;

/**
 * A Project Zomboid install next to RimWorld: a local and a Workshop mod active, another
 * local mod inactive, and a server whose list names them the other way round.
 */
const ZOMBOID_FILES = {
  // A JVM crash report in the game folder, and the session log in the user folder.
  "steam-library/steamapps/common/ProjectZomboid/hs_err_pid4242.log":
    "# A fatal error has been detected by the Java Runtime Environment\n",
  [`home/Zomboid/console.txt`]: "LOG  : General      f:0> loading world\n",
  "steam-library/steamapps/common/ProjectZomboid/media/lua/shared/readme.txt":
    "Fake game folder.\n",
  "steam-library/steamapps/workshop/content/108600/1000000010/mods/TestPzWs/42/mod.info":
    "name=Test PZ Workshop\nid=TestPzWs\n",
  // Both active mods ship this file; TestPzWs loads last, so its copy wins.
  [`${USER_DIR}/mods/TestPzA/42/media/lua/shared/TestShared.lua`]: "-- A\n",
  "steam-library/steamapps/workshop/content/108600/1000000010/mods/TestPzWs/42/media/lua/shared/TestShared.lua":
    "-- Workshop\n",
  [`${USER_DIR}/version.txt`]: "42.21.0 e2e\n",
  [`${USER_DIR}/mods/TestPzA/42/mod.info`]: "name=Test PZ A\nid=TestPzA\n",
  [`${USER_DIR}/mods/TestPzB/42/mod.info`]: "name=Test PZ B\nid=TestPzB\nrequire=\\TestPzA\n",
  [`${USER_DIR}/mods/default.txt`]:
    "VERSION = 1,\n\nmods\n{\n    mod = TestPzA,\n    mod = TestPzWs,\n}\n\nmaps\n{\n    map = Muldraugh, KY,\n}\n",
  [SERVER_INI]:
    "Public=false\r\nMods=TestPzB;TestPzA\r\nMap=Muldraugh, KY\r\nWorkshopItems=\r\nPVP=true\r\n",
};

test.use({ seedFiles: ZOMBOID_FILES });

async function openZomboid(app: App): Promise<void> {
  const page = app.page;
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("button", { name: "Games", exact: true }).click();
  const card = page.getByRole("article", { name: "Project Zomboid", exact: true });
  await expect(card).toContainText("Detected");
  await card.getByRole("button").first().click();
  await page
    .getByRole("article", { name: "Default", exact: true })
    .getByRole("button", { name: "Open", exact: true })
    .click();
  await expect.poll(() => listIds(page, "active")).toEqual(["TestPzA", "TestPzWs"]);
}

test("Project Zomboid opens from the games screen and saves default.txt", async ({ app }) => {
  const page = app.page;
  await openZomboid(app);
  await expect.poll(() => listIds(page, "inactive")).toEqual(["TestPzB"]);
  await modRow(page, "inactive", "TestPzB").dblclick();
  await expect.poll(() => listIds(page, "active")).toEqual(["TestPzA", "TestPzWs", "TestPzB"]);
  await button(page, "Save").click();

  const defaultTxt = join(app.sandbox.root, USER_DIR, "mods", "default.txt");
  await expect
    .poll(() => readFile(defaultTxt, "utf8"))
    .toBe(
      "VERSION = 1,\n\nmods\n{\n    mod = TestPzA,\n    mod = TestPzWs,\n    mod = TestPzB,\n}\n\nmaps\n{\n    map = Muldraugh, KY,\n}\n",
    );
});

test("the file conflicts dialog shows which active mod's copy the game uses", async ({ app }) => {
  await openZomboid(app);
  await chooseMenuItem(app.page, "Mods", "File conflicts…");
  const row = app.page
    .getByTestId("file-conflicts")
    .locator('[data-path="lua/shared/TestShared.lua"]');
  await expect(row).toContainText("TestPzWs is used");
  await expect(row).toContainText("over TestPzA");
});

test("RimWorld lists no file conflicts", async ({ app }) => {
  const item = await menuItem(app.page, "Mods", "Check for mod updates");
  await expect(item).toBeVisible();
  await expect(app.page.getByRole("menuitem", { name: "File conflicts…" })).toHaveCount(0);
});

test("the log viewer lists the JVM crash report from the game folder", async ({ app }) => {
  await openZomboid(app);
  await openLogTab(app.page);
  const files = app.page.getByLabel("Log file");
  await expect(files.locator("option", { hasText: "Crash · hs_err_pid4242.log" })).toHaveCount(1);
  await files.selectOption("hs_err_pid4242.log");
  await expect(app.page.getByTestId("log-view")).toContainText("A fatal error has been detected");
});

test("RimWorld has no saves or servers to save the list into", async ({ app }) => {
  const item = await menuItem(app.page, "File", "Export list…");
  await expect(item).toBeVisible();
  await expect(
    app.page.getByRole("menuitem", { name: "Save list into a save or server…" }),
  ).toHaveCount(0);
});

test.describe("with a server list chosen in the dialog", () => {
  const SAVE_LIST = `${USER_DIR}/Saves/Sandbox/Test save/mods.txt`;

  test.use({
    seedFiles: {
      ...ZOMBOID_FILES,
      [SAVE_LIST]: "VERSION = 1,\n\nmods\n{\n    mod = TestPzB,\n}\n",
      // A hosted server's world: it has no list of its own, the server's plays.
      [`${USER_DIR}/Saves/Multiplayer/test/map_t.bin`]: "map",
    },
  });

  test("the picker shows what goes in and out, and Cancel writes nothing", async ({ app }) => {
    await openZomboid(app);
    const dialog = await pickList(app, "Save list into a save or server…", "Servers");
    const saves = dialog.getByRole("region", { name: "Saves" }).getByTestId("other-list");
    await expect(saves).toHaveCount(1);
    await expect(saves).toContainText("Test save");
    await expect(saves).toContainText("Sandbox");
    await expect(dialog.getByTestId("history-added")).toContainText("Test PZ Workshop");
    await expect(dialog.getByTestId("history-removed")).toContainText("Test PZ B");
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).toBeHidden();
    expect(await readFile(join(app.sandbox.root, SERVER_INI), "utf8")).toBe(
      "Public=false\r\nMods=TestPzB;TestPzA\r\nMap=Muldraugh, KY\r\nWorkshopItems=\r\nPVP=true\r\n",
    );
  });

  test("the list is saved into the server, keeping its other keys", async ({ app }) => {
    await openZomboid(app);
    const dialog = await pickList(app, "Save list into a save or server…", "Servers");
    await dialog.getByRole("button", { name: "Write the list" }).click();
    await expect
      .poll(() => readFile(join(app.sandbox.root, SERVER_INI), "utf8"))
      .toBe(
        "Public=false\r\nMods=TestPzA;TestPzWs\r\nMap=Muldraugh, KY\r\nWorkshopItems=1000000010\r\nPVP=true\r\n",
      );
  });

  test("the list is saved into a save", async ({ app }) => {
    await openZomboid(app);
    const dialog = await pickList(app, "Save list into a save or server…", "Saves");
    await expect(dialog.getByTestId("history-removed")).toContainText("Test PZ B");
    await dialog.getByRole("button", { name: "Write the list" }).click();
    await expect
      .poll(() => readFile(join(app.sandbox.root, SAVE_LIST), "utf8"))
      .toBe("VERSION = 1,\n\nmods\n{\n    mod = TestPzA,\n    mod = TestPzWs,\n}\n");
  });

  test("the server's list loads like a save's", async ({ app }) => {
    await openZomboid(app);
    const dialog = await pickList(app, "Import from a save…", "Servers");
    await expect(dialog.getByTestId("history-added")).toContainText("Test PZ B");
    await dialog.getByRole("button", { name: "Import" }).click();
    await expect.poll(() => listIds(app.page, "active")).toEqual(["TestPzB", "TestPzA"]);
  });
});

/** Opens the picker from the File menu and picks the only save or server of `group`. */
async function pickList(app: App, item: string, group: "Saves" | "Servers") {
  await chooseMenuItem(app.page, "File", item);
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("region", { name: group }).getByTestId("other-list").click();
  return dialog;
}

test.describe("with a server that names maps", () => {
  test.use({
    seedFiles: {
      ...ZOMBOID_FILES,
      // The active Workshop mod brings a map; the inactive TestPzB's map leaves the server.
      "steam-library/steamapps/workshop/content/108600/1000000010/mods/TestPzWs/42/media/maps/TestPzWsMap/map.info":
        "title=Test PZ Workshop map\n",
      [`${USER_DIR}/mods/TestPzB/42/media/maps/TestPzBMap/map.info`]: "title=Test PZ B map\n",
      [SERVER_INI]: "Mods=TestPzB\r\nMap=TestPzBMap;TestPzGone;Muldraugh, KY\r\nWorkshopItems=\r\n",
    },
  });

  test("saving into the server updates its maps and names the unknown one", async ({ app }) => {
    await openZomboid(app);
    const dialog = await pickList(app, "Save list into a save or server…", "Servers");
    await dialog.getByRole("button", { name: "Write the list" }).click();
    await expect
      .poll(() => readFile(join(app.sandbox.root, SERVER_INI), "utf8"))
      .toBe(
        "Mods=TestPzA;TestPzWs\r\nMap=TestPzGone;TestPzWsMap;Muldraugh, KY\r\nWorkshopItems=1000000010\r\n",
      );
    await expect(
      app.page.getByText("Kept TestPzGone in the list: no installed mod provides it"),
    ).toBeVisible();
  });
});

test("a Zomboid instance with its own data keeps its own local mods and launches with -cachedir", async ({
  app,
}) => {
  const page = app.page;
  await openZomboid(app);
  const gameDir = join(app.sandbox.root, "steam-library/steamapps/common/ProjectZomboid");
  await writeFile(join(gameDir, "ProjectZomboid64.exe"), "fake executable fixture");

  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("button", { name: "Instance", exact: true }).click();
  await page.getByRole("menuitem", { name: "New instance…" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill("Own data");
  await dialog.getByRole("checkbox", { name: "Separate game version" }).check();
  await dialog.getByRole("textbox", { name: "Game copy folder" }).fill(gameDir);
  await dialog.getByRole("button", { name: "Create" }).click();
  await expect(dialog).toBeHidden();

  // The copied list keeps TestPzA, but the instance has no local mods yet: only the Workshop one exists.
  await expect.poll(() => listIds(page, "inactive")).toEqual([]);
  await expect(modRow(page, "active", "TestPzWs")).toBeVisible();
  const data = join(app.sandbox.configDir, "zomboid@own-data", "game-data");
  const settings = JSON.parse(
    await readFile(join(app.sandbox.configDir, "zomboid@own-data", "settings.json"), "utf8"),
  ) as { launch_args: string };
  expect(settings.launch_args).toContain("-cachedir=");
  expect(settings.launch_args).toContain("game-data");
  await expect
    .poll(() => readFile(join(data, "mods", "default.txt"), "utf8"))
    .toContain("mod = TestPzA,");
});

/**
 * Node standing in for the game: it finds its `-cachedir` folder, logs that it loaded TestPzA
 * (not TestPzWs), a Lua error from it and that it turned itself off there and, if the list ends
 * with the probe mod, leaves the note the probe writes.
 */
const FAKE_GAME =
  "const fs=require('fs'),p=require('path'),n=String.fromCharCode(10);" +
  "const dir=process.argv.find((a)=>a.startsWith('-cachedir=')).slice(10);" +
  "const list=fs.readFileSync(p.join(dir,'mods','default.txt'),'utf8');" +
  "fs.writeFileSync(p.join(dir,'console.txt'),['LOG  : Mod          f:0> loading TestPzA','LOG  : Mod          f:0> loading OxiAgentBridge'," +
  "'ERROR: General      f:0> Lua((MOD:Test PZ A)).TestShared.lua> Exception thrown'," +
  "'LOG  : General      f:0> [TestPzA] Disabled after API error: a method is missing',''].join(n));" +
  "const ready=list.includes('mod = OxiAgentBridge,')&&fs.existsSync(p.join(dir,'mods','TestPzA'));" +
  "if(ready){fs.mkdirSync(p.join(dir,'Lua'),{recursive:true});fs.writeFileSync(p.join(dir,'Lua','oxi_agent_bridge_ready.txt'),'loaded')}";

test("testing the list runs the game in its own folder and names the mods that failed", async ({
  app,
}) => {
  await openZomboid(app);
  const gameDir = join(app.sandbox.root, "steam-library/steamapps/common/ProjectZomboid");
  await copyFile(process.execPath, join(gameDir, "ProjectZomboid64.exe"));
  const settingsFile = join(app.sandbox.configDir, "zomboid", "settings.json");
  const saved = JSON.parse(await readFile(settingsFile, "utf8").catch(() => "{}")) as object;
  await writeFile(settingsFile, JSON.stringify({ ...saved, launch_args: `-e "${FAKE_GAME}" --` }));

  await chooseMenuItem(app.page, "Mods", "Test the list…");
  const report = app.page.getByTestId("list-test");
  await expect(report).toHaveAttribute("data-outcome", "loaded", { timeout: 30_000 });
  await expect(report.getByTestId("list-test-mods")).toHaveText("Test PZ A (1)");
  await expect(report.getByTestId("list-test-missing")).toHaveText("Test PZ Workshop");
  const disabled = report.getByTestId("list-test-disabled").getByRole("listitem");
  await expect(disabled).toHaveAttribute("data-mod", "TestPzA");
  await expect(disabled).toContainText("Test PZ A");
  await expect(disabled).toContainText("Disabled after API error: a method is missing");

  const userList = await readFile(join(app.sandbox.root, USER_DIR, "mods", "default.txt"), "utf8");
  expect(userList).not.toContain("OxiAgentBridge");
});
