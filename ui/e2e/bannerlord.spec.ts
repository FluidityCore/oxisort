import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, listIds, modRow } from "./ui";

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
