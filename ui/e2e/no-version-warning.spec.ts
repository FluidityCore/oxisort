import { writeFile } from "node:fs/promises";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, addMod, modsConfigXml } from "./sandbox";
import { button, chooseMenuItem, issuesToggle, listIds, settingsDialog, settingsTab } from "./ui";

const WARNING = "Doesn't declare support for game version";

// Two active mods declare only an older game version; the list names one of them
// (in another case, as the real list does) and a mod that isn't installed.
test.use({ noVersionWarning: { ids: ["Test.Mod.Listed", "Not.Installed"] } });

/** The rows of the issues panel that are about a mod's game version. */
function versionWarnings(app: App) {
  return app.page.getByTestId("issue-row").filter({ hasText: WARNING });
}

async function withOutdatedMods(app: App) {
  // Oxisort keeps its own active list and only adopts a ModsConfig.xml changed
  // from outside (as the game does) once it published that file itself.
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText(/^Saved \d+ active mods$/)).toBeVisible();
  await addMod(app.sandbox, "listed", {
    name: "Listed Mod",
    packageId: "test.mod.listed",
    supportedVersions: ["1.6"],
  });
  await addMod(app.sandbox, "unlisted", {
    name: "Unlisted Mod",
    packageId: "test.mod.unlisted",
    supportedVersions: ["1.6"],
  });
  await writeFile(
    app.sandbox.modsConfigPath,
    modsConfigXml([...INITIAL_ACTIVE, "test.mod.listed", "test.mod.unlisted"]),
    "utf8",
  );
  await button(app.page, "Rescan").click();
  const added = ["test.mod.listed", "test.mod.unlisted"];
  await expect.poll(() => listIds(app.page, "active")).toEqual(expect.arrayContaining(added));
  await issuesToggle(app.page).click();
}

async function downloadList(app: App) {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Databases");
  const dialog = settingsDialog(app.page);
  const status = dialog.getByTestId("no-version-warning-status");
  await expect(status).toContainText("not downloaded yet");
  await dialog.getByRole("button", { name: "Download No Version Warning list" }).click();
  await expect(status).toContainText("2 mods · updated");
  await expect(
    dialog.getByRole("button", { name: "Update No Version Warning list" }),
  ).toBeEnabled();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

test("without the list, both outdated mods warn about their version", async ({ app }) => {
  await withOutdatedMods(app);
  await expect(versionWarnings(app)).toHaveCount(2);
  expect(app.noVersionWarningServer?.downloads()).toBe(0);
});

test("after downloading the list, a listed mod no longer warns and the others still do", async ({
  app,
}) => {
  await withOutdatedMods(app);
  await downloadList(app);

  await expect(versionWarnings(app)).toHaveCount(1);
  await expect(versionWarnings(app)).toContainText("Unlisted Mod");
  expect(app.noVersionWarningServer?.downloads()).toBe(1);
});

test("the list stays applied after a rescan", async ({ app }) => {
  await withOutdatedMods(app);
  await downloadList(app);
  await button(app.page, "Rescan").click();
  // The panel may start collapsed again after a scan.
  if ((await issuesToggle(app.page).getAttribute("data-state")) !== "open") {
    await issuesToggle(app.page).click();
  }

  await expect(versionWarnings(app)).toHaveCount(1);
});
