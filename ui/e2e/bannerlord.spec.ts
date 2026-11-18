import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, chooseMenuItem, listIds, menuItem, modRow, openLogTab } from "./ui";

const GAME = "steam-library/steamapps/common/Mount & Blade II Bannerlord";
const LAUNCHER_DATA = "home/Documents/Mount and Blade II Bannerlord/Configs/LauncherData.xml";

const submodule = (id: string, extra = "") =>
  `<Module><Id value="${id}"/><Name value="${id}"/><Version value="v1.0.0"/>${extra}</Module>`;

/** A Bannerlord install next to RimWorld: two official modules and a community one. */
const BANNERLORD_FILES = {
  [`${GAME}/Modules/Native/SubModule.xml`]: submodule("Native", '<ModuleType value="Official"/>'),
  [`${GAME}/Modules/SandBoxCore/SubModule.xml`]: submodule(
    "SandBoxCore",
    '<ModuleType value="Official"/>',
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

test("the log viewer reads rgl_log and explains a data conflict between mods", async ({ app }) => {
  await openBannerlord(app);
  await openLogTab(app.page);
  await expect(app.page.getByLabel("Log file")).toHaveValue("rgl_log_1234.txt");
  await expect(
    app.page.getByTestId("log-view").getByRole("button", { name: "Duplicate definition" }),
  ).toBeVisible();
});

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
