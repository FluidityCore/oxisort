import { expect, test, type App } from "./app";
import { button, issuesToggle, listIds, modRow } from "./ui";

const GAME = "steam-library/steamapps/common/Mount & Blade II Bannerlord";
const LAUNCHER_DATA = "home/Documents/Mount and Blade II Bannerlord/Configs/LauncherData.xml";

const submodule = (id: string, extra = "") =>
  `<Module><Id value="${id}"/><Name value="${id}"/><Version value="v1.0.0"/>${extra}</Module>`;

/** `LauncherData.xml` with `ids` selected, in that order. */
function launcherData(ids: string[]): string {
  const entry = (id: string) =>
    `      <UserModData>\r\n        <Id>${id}</Id>\r\n        <LastKnownVersion>v1.0.0</LastKnownVersion>\r\n        <IsSelected>true</IsSelected>\r\n      </UserModData>\r\n`;
  return `\ufeff<?xml version="1.0" encoding="utf-8"?>\r\n<UserData>\r\n  <SingleplayerData>\r\n    <ModDatas>\r\n${ids.map(entry).join("")}    </ModDatas>\r\n  </SingleplayerData>\r\n  <MultiplayerData>\r\n    <ModDatas />\r\n  </MultiplayerData>\r\n</UserData>`;
}

/**
 * A Bannerlord install next to RimWorld: two official modules, a library, a module that needs
 * a newer version of it, and one that needs a module that isn't installed. The list is unsorted.
 */
const MODULE_FILES = {
  [`${GAME}/Modules/Native/SubModule.xml`]: submodule("Native", '<ModuleType value="Official"/>'),
  [`${GAME}/Modules/SandBoxCore/SubModule.xml`]: submodule(
    "SandBoxCore",
    '<ModuleType value="Official"/>',
  ),
  [`${GAME}/Modules/TestLib/SubModule.xml`]: submodule("test.lib"),
  [`${GAME}/Modules/TestDependent/SubModule.xml`]: submodule(
    "test.dependent",
    '<DependedModules><DependedModule Id="Native"/><DependedModule Id="test.lib" DependentVersion="v2.0.0"/></DependedModules>',
  ),
  [`${GAME}/Modules/TestNeedy/SubModule.xml`]: submodule(
    "test.needy",
    '<DependedModules><DependedModule Id="test.absent"/></DependedModules>',
  ),
  [`${GAME}/bin/Win64_Shipping_Client/Version.xml`]:
    '<Version><Singleplayer Value="v1.4.8"/></Version>',
  [LAUNCHER_DATA]: launcherData(["test.dependent", "test.lib", "SandBoxCore", "Native"]),
};

test.use({ seedFiles: MODULE_FILES });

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
  await expect
    .poll(() => listIds(page, "active"))
    .toEqual(["test.dependent", "test.lib", "SandBoxCore", "Native"]);
}

test("sorting puts the official modules first and a library before the module that needs it", async ({
  app,
}) => {
  const page = app.page;
  await openBannerlord(app);
  await button(page, "Sort").click();

  await expect(page.getByText("Mods sorted")).toBeVisible();
  expect(await listIds(page, "active")).toEqual([
    "Native",
    "SandBoxCore",
    "test.lib",
    "test.dependent",
  ]);
});

test("the issues name a missing module and a library older than required", async ({ app }) => {
  const page = app.page;
  await openBannerlord(app);
  await modRow(page, "inactive", "test.needy").dblclick();
  await issuesToggle(page).click();

  // Selecting a module also shows its issues in the details: look in the issues panel.
  const issue = (name: string) => page.getByRole("button", { name, exact: true });
  await expect(issue("Has errors test.needy Requires test.absent (not installed)")).toBeVisible();
  await expect(
    issue("Has warnings test.dependent Requires test.lib version v2.0.0 or newer (active: v1.0.0)"),
  ).toBeVisible();
});
