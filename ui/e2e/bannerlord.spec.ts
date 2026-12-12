import { copyFile, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, chooseMenuItem, issuesToggle, listIds, menuItem, modRow, openLogTab } from "./ui";

const GAME = "steam-library/steamapps/common/Mount & Blade II Bannerlord";
const LAUNCHER_DATA = "home/Documents/Mount and Blade II Bannerlord/Configs/LauncherData.xml";

const submodule = (id: string, extra = "") =>
  `<Module><Id value="${id}"/><Name value="${id}"/><Version value="v1.0.0"/>${extra}</Module>`;

/** A DLL to load, which makes a module a code one. */
const DLL =
  '<SubModules><SubModule><Name value="Main"/><DLLName value="Test.dll"/></SubModule></SubModules>';

/**
 * A Bannerlord install next to RimWorld: two official modules, as in the game Native with DLLs
 * and SandBoxCore with only data, and a community one.
 */
const BANNERLORD_FILES = {
  [`${GAME}/Modules/Native/SubModule.xml`]: submodule(
    "Native",
    `<ModuleType value="Official"/>${DLL}`,
  ),
  [`${GAME}/Modules/SandBoxCore/SubModule.xml`]: submodule(
    "SandBoxCore",
    '<ModuleType value="Official"/><SubModules />',
  ),
  [`${GAME}/Modules/TestModule/SubModule.xml`]: submodule("test.module"),
  [`${GAME}/bin/Win64_Shipping_Client/Version.xml`]:
    '<Version><Singleplayer Value="v1.4.8"/></Version>',
  "home/ProgramData/Mount and Blade II Bannerlord/logs/rgl_log_1234.txt":
    "[12:00:00.000] Error: There is a duplicate key sequence 'test_piece' for the 'CraftingPiece_unique_attribute' key\r\n",
  [LAUNCHER_DATA]:
    '\ufeff<?xml version="1.0" encoding="utf-8"?>\r\n<UserData>\r\n  <SingleplayerData>\r\n    <ModDatas>\r\n      <UserModData>\r\n        <Id>Native</Id>\r\n        <LastKnownVersion>v1.0.0</LastKnownVersion>\r\n        <IsSelected>true</IsSelected>\r\n      </UserModData>\r\n      <UserModData>\r\n        <Id>SandBoxCore</Id>\r\n        <LastKnownVersion>v1.0.0</LastKnownVersion>\r\n        <IsSelected>true</IsSelected>\r\n      </UserModData>\r\n    </ModDatas>\r\n  </SingleplayerData>\r\n  <MultiplayerData>\r\n    <ModDatas />\r\n  </MultiplayerData>\r\n</UserData>',
};

test.use({ seedFiles: BANNERLORD_FILES });

async function openBannerlord(app: App): Promise<void> {
  const page = app.page;
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("button", { name: "Games", exact: true }).click();
  const card = page.getByRole("article", { name: "Mount & Blade II: Bannerlord", exact: true });
  await expect(card).toContainText("Detected");
  await card.getByRole("button").first().click();
  await page
    .getByRole("article", { name: "Default", exact: true })
    .getByRole("button", { name: "Open", exact: true })
    .click();
}

test("Bannerlord saves its list to LauncherData.xml and reads it back", async ({ app }) => {
  const page = app.page;
  await openBannerlord(app);
  await expect.poll(() => listIds(page, "active")).toEqual(["Native", "SandBoxCore"]);
  await modRow(page, "inactive", "test.module").dblclick();
  await expect
    .poll(() => listIds(page, "active"))
    .toEqual(["Native", "SandBoxCore", "test.module"]);
  await button(page, "Save").click();

  const file = join(app.sandbox.root, LAUNCHER_DATA);
  await expect.poll(() => readFile(file, "utf8")).toContain("<Id>test.module</Id>");
  const text = await readFile(file, "utf8");
  expect(text.startsWith("\ufeff")).toBe(true);
  expect(text).toContain("<MultiplayerData>\r\n    <ModDatas />\r\n  </MultiplayerData>");

  await button(page, "Rescan").click();
  await expect
    .poll(() => listIds(page, "active"))
    .toEqual(["Native", "SandBoxCore", "test.module"]);
});

test("the type filter tells modules with a DLL from data-only ones", async ({ app }) => {
  const page = app.page;
  await openBannerlord(app);
  await page.getByTestId("active-list").getByRole("button", { name: "More filters" }).click();
  const panel = page.getByRole("dialog", { name: "Filters" });

  await panel.getByRole("button", { name: "C#", exact: true }).click();
  await expect.poll(() => listIds(page, "active")).toEqual(["Native"]);

  await panel.getByRole("button", { name: "XML only" }).click();
  await expect.poll(() => listIds(page, "active")).toEqual(["SandBoxCore"]);
});

test.describe("with a module made for an older game", () => {
  // The game and Native at v1.5.7; test.module requires Native v1.4.8.
  test.use({
    seedFiles: {
      ...BANNERLORD_FILES,
      [`${GAME}/bin/Win64_Shipping_Client/Version.xml`]:
        '<Version><Singleplayer Value="v1.5.7"/></Version>',
      [`${GAME}/Modules/Native/SubModule.xml`]:
        '<Module><Id value="Native"/><Name value="Native"/><Version value="v1.5.7"/><ModuleType value="Official"/></Module>',
      [`${GAME}/Modules/TestModule/SubModule.xml`]: submodule(
        "test.module",
        '<DependedModules><DependedModule Id="Native" DependentVersion="v1.4.8"/></DependedModules>',
      ),
    },
  });

  test("the issues panel warns with both versions", async ({ app }) => {
    await openBannerlord(app);
    await modRow(app.page, "inactive", "test.module").dblclick();
    await issuesToggle(app.page).click();
    await expect(
      app.page.getByTestId("issue-row").filter({ hasText: "test.module" }),
    ).toContainText("Made for game version v1.4.8, older than the installed v1.5.7");
  });
});

test("the log viewer reads rgl_log and explains a data conflict between mods", async ({ app }) => {
  await openBannerlord(app);
  await openLogTab(app.page);
  await expect(app.page.getByLabel("Log file")).toHaveValue("rgl_log_1234.txt");
  await expect(
    app.page.getByTestId("log-view").getByRole("button", { name: "Duplicate definition" }),
  ).toBeVisible();
});

/**
 * Node standing in for the game: in `rgl_log_<pid>.txt`, next to the seeded log, it repeats its
 * arguments, finds the Native and TestModule folders (not SandBoxCore) and logs a data conflict;
 * a second later it runs `end` (reaching the main menu, or crashing), then runs until it is
 * asked to close.
 */
const fakeBannerlord = (end: string) =>
  "const fs=require('fs'),p=require('path'),n=String.fromCharCode(13,10);" +
  "const dir=p.join(process.env.OXISORT_HOME,'ProgramData','Mount and Blade II Bannerlord','logs');" +
  "const file=p.join(dir,'rgl_log_'+process.pid+'.txt');" +
  "const line=(text)=>fs.appendFileSync(file,'[12:00:00.000] '+text+' '+n);" +
  "line('Command Args: '+process.argv.slice(1).join(' '));" +
  "for(const folder of ['Native','TestModule'])line('LoadWithFullPath  subModulePath = ..\\\\..\\\\Modules\\\\'+folder+'/SubModule.xml');" +
  "line('Error: There is a duplicate key sequence for the CraftingPiece key');" +
  `setTimeout(()=>{${end}},1000);` +
  "for(const signal of ['SIGHUP','SIGINT','SIGTERM','SIGBREAK'])process.on(signal,()=>process.exit(0));" +
  "setInterval(()=>{},1000);setTimeout(()=>process.exit(1),120000);";

const REACHES_MENU = "line('Initial Screen: Video is playing after refresh: True')";
// As in a real v1.5.7 log: a line of its own after a blank one, then the crash window waits.
const CRASHES =
  "line('');fs.appendFileSync(file,n+'Unhandled Exception Code 0xE0434352 at adress 0x7FFF42F2569A'+n)";

/** Opens Bannerlord with test.module active and `code` standing in for the game. */
async function withFakeGame(app: App, code: string, exe?: string): Promise<void> {
  await openBannerlord(app);
  await modRow(app.page, "inactive", "test.module").dblclick();
  const settingsFile = join(app.sandbox.configDir, "bannerlord", "settings.json");
  const saved = JSON.parse(await readFile(settingsFile, "utf8").catch(() => "{}")) as object;
  // The game takes its list first, so Node runs as a wrapper: `node -e <code> <exe> <args>`.
  const launchArgs = `"${process.execPath}" -e "${code}" %command%`;
  await writeFile(settingsFile, JSON.stringify({ ...saved, launch_args: launchArgs }));
  const target = join(app.sandbox.root, GAME, "bin/Win64_Shipping_Client/Bannerlord.exe");
  await (exe ? copyFile(exe, target) : writeFile(target, ""));
}

/** Windows PowerShell, copied as the game's executable so its window belongs to "Bannerlord.exe". */
const POWERSHELL = join(
  process.env.SystemRoot ?? "C:/Windows",
  "System32/WindowsPowerShell/v1.0/powershell.exe",
);

/** Makes the fake game start "Bannerlord.exe" (PowerShell) with a window titled `title`. */
function opensWindow(title: string): string {
  const script =
    "Add-Type -AssemblyName System.Windows.Forms;" +
    `$f=New-Object Windows.Forms.Form;$f.Text='${title}';[void]$f.ShowDialog()`;
  const encoded = Buffer.from(script, "utf16le").toString("base64");
  return (
    "require('child_process').spawn(process.argv[1]," +
    `['-NoProfile','-EncodedCommand','${encoded}'],{stdio:'ignore'})`
  );
}

test("testing the list reads the run's rgl_log, closes the game and leaves LauncherData.xml alone", async ({
  app,
}) => {
  test.setTimeout(120_000);
  await withFakeGame(app, fakeBannerlord(REACHES_MENU));

  await chooseMenuItem(app.page, "Mods", "Test the list…");
  await expect(app.page.getByText("closes it once it reaches the main menu")).toBeVisible();
  const report = app.page.getByTestId("list-test");
  await expect(report).toHaveAttribute("data-outcome", "loaded", { timeout: 60_000 });
  await expect(report.getByTestId("list-test-missing")).toHaveText("SandBoxCore");
  await expect(report).toContainText("duplicate key sequence");
  await expect(report).toContainText("rgl_log_");

  const list = await readFile(join(app.sandbox.root, LAUNCHER_DATA), "utf8");
  expect(list).toBe(BANNERLORD_FILES[LAUNCHER_DATA]);
});

test("a crash in the run's rgl_log ends the test without waiting for the crash window", async ({
  app,
}) => {
  await withFakeGame(app, fakeBannerlord(CRASHES));

  await chooseMenuItem(app.page, "Mods", "Test the list…");
  const report = app.page.getByTestId("list-test");
  await expect(report).toHaveAttribute("data-outcome", "crashed", { timeout: 30_000 });
  await expect(report).toContainText("closed because of an error");
  await expect(report).toContainText("Unhandled Exception Code 0xE0434352");
  await expect(report.getByTestId("list-test-missing")).toHaveCount(0);
});

// A real window with that title, owned by "Bannerlord.exe", stands in for ButterLib's crash
// report and the engine's question.
for (const [title, outcome, text] of [
  ["Bannerlord Crash Report", "crashed", "closed because of an error"],
  ["Safe Mode", "blocked", "waits for an answer (“Safe Mode”)"],
] as const) {
  test(`a "${title}" window ends the test as ${outcome} without waiting for the user`, async ({
    app,
  }) => {
    await withFakeGame(app, fakeBannerlord(opensWindow(title)), POWERSHELL);

    await chooseMenuItem(app.page, "Mods", "Test the list…");
    const report = app.page.getByTestId("list-test");
    await expect(report).toHaveAttribute("data-outcome", outcome, { timeout: 30_000 });
    await expect(report).toContainText(text);
  });
}

const SAVE = "home/Documents/Mount and Blade II Bannerlord/Game Saves/Test.sav";

/**
 * A `.sav` listing `modules`: its 4-byte little-endian header length, the JSON
 * header and some binary data. Headers stay under 128 bytes, so every length
 * byte is written as itself.
 */
function save(modules: string): string {
  const json = JSON.stringify({ List: { Modules: modules, CharacterName: "Test" } });
  return String.fromCharCode(json.length, 0, 0, 0) + json + "\u0000\u0001\u0002data";
}

test.describe("with a save chosen in the dialog", () => {
  test.use({
    dialogFile: SAVE,
    seedFiles: { ...BANNERLORD_FILES, [SAVE]: save("Native;test.module;SandBoxCore;Gone Mod") },
  });

  test("Import from a save loads its modules in order and warns about the missing one", async ({
    app,
  }) => {
    await openBannerlord(app);
    await chooseMenuItem(app.page, "File", "Import from a save…");
    await expect
      .poll(() => listIds(app.page, "active"))
      .toEqual(["Native", "test.module", "SandBoxCore"]);
    await expect(app.page.getByText("aren't installed: Gone Mod")).toBeVisible();
  });

  test("Bannerlord offers no saving the list into a save", async ({ app }) => {
    await openBannerlord(app);
    await expect(await menuItem(app.page, "File", "Export list…")).toBeVisible();
    await expect(
      app.page.getByRole("menuitem", { name: "Save list into a save or server…" }),
    ).toHaveCount(0);
  });
});

test.describe("comparing with the latest save", () => {
  test.use({
    seedFiles: {
      ...BANNERLORD_FILES,
      [SAVE]: save("Native;test.module"),
      "oxisort/bannerlord/settings.json": JSON.stringify({ compare_last_save: true }),
    },
  });

  test("the list marks the modules that differ from the newest .sav", async ({ app }) => {
    await openBannerlord(app);
    const mark = (list: "active" | "inactive", id: string) =>
      modRow(app.page, list, id).getByTestId("save-mark");
    await expect(mark("active", "SandBoxCore")).toHaveText("new");
    await expect(mark("inactive", "test.module")).toHaveText("in last save");
    await expect(mark("active", "Native")).toHaveCount(0);
    await expect(app.page.getByTestId("save-counter")).toHaveText("2 differ from the last save");
  });
});

test.describe("with the NavalDLC expansion installed", () => {
  test.use({
    seedFiles: {
      ...BANNERLORD_FILES,
      [`${GAME}/Modules/NavalDLC/SubModule.xml`]: submodule(
        "NavalDLC",
        '<ModuleType value="OfficialOptional"/>',
      ),
    },
  });

  test("official modules can't be deleted, a community module in Modules can", async ({ app }) => {
    const page = app.page;
    await openBannerlord(app);
    const deleteItem = page.getByRole("menuitem", { name: /^Delete…$/ });
    for (const [list, id] of [
      ["active", "Native"],
      ["inactive", "NavalDLC"],
    ] as const) {
      await modRow(page, list, id).click({ button: "right" });
      await expect(page.getByRole("menuitem", { name: "Copy id" })).toBeVisible();
      await expect(deleteItem).toHaveCount(0);
      await page.keyboard.press("Escape");
    }
    await modRow(page, "inactive", "test.module").click({ button: "right" });
    await expect(deleteItem).toBeVisible();
  });

  test("Clear keeps the official modules, and drops NavalDLC with the DLC box", async ({ app }) => {
    const page = app.page;
    await openBannerlord(app);
    const clear = async (removeExpansions: boolean) => {
      await chooseMenuItem(page, "Mods", "Clear active list…");
      const dialog = page.getByRole("alertdialog", { name: "Clear the active list?" });
      if (removeExpansions) {
        await dialog.getByRole("checkbox", { name: "Also remove the expansions (DLC)" }).click();
      }
      await dialog.getByRole("button", { name: "Clear", exact: true }).click();
    };
    for (const id of ["NavalDLC", "test.module"]) {
      await modRow(page, "inactive", id).dblclick();
    }
    await expect
      .poll(() => listIds(page, "active"))
      .toEqual(["Native", "SandBoxCore", "NavalDLC", "test.module"]);

    await clear(false);
    await expect.poll(() => listIds(page, "active")).toEqual(["Native", "SandBoxCore", "NavalDLC"]);

    await clear(true);
    await expect.poll(() => listIds(page, "active")).toEqual(["Native", "SandBoxCore"]);
    await expect(modRow(page, "inactive", "NavalDLC")).toBeVisible();
  });
});
