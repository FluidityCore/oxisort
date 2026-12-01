import { stat } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { toddsArgs, toddsFolders } from "./todds";
import { chooseMenuItem, modRow, settingsDialog, settingsTab } from "./ui";

const LOCAL = "test.mod.a";

/** The file of folders the app hands todds as its last argument. */
function listFile(app: App): string {
  return join(app.sandbox.configDir, "todds", "paths.txt");
}

async function openMenu(app: App, id: string) {
  await modRow(app.page, "active", id).click({ button: "right" });
  await expect(app.page.getByRole("menu")).toBeVisible();
}

function menuItem(app: App, name: string | RegExp) {
  return app.page.getByRole("menuitem", { name });
}

function toddsDialog(app: App, name: string | RegExp) {
  return app.page.getByRole("dialog", { name });
}

test.describe("without todds", () => {
  test("optimizing says todds has to be installed first", async ({ app }) => {
    await modRow(app.page, "active", LOCAL).click();
    await openMenu(app, LOCAL);
    await menuItem(app, "Optimize textures").click();

    await expect(
      app.page.getByText("todds isn't installed. Install it in Settings first."),
    ).toBeVisible();
    await expect(toddsDialog(app, /Optimize textures/)).toBeHidden();
  });

  test("Settings offers to install it", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Textures");
    const dialog = settingsDialog(app.page);
    await expect(dialog.getByTestId("todds-status")).toHaveText("Not installed");
    await expect(dialog.getByRole("button", { name: "Install todds" })).toBeEnabled();
  });
});

test.describe("with todds installed", () => {
  test.use({ todds: true });

  test("optimizing a mod shows the progress and the success", async ({ app }) => {
    await openMenu(app, LOCAL);
    await menuItem(app, "Optimize textures").click();

    const dialog = toddsDialog(app, "Optimize textures");
    await expect(dialog).toBeVisible();
    await expect(dialog.getByTestId("todds-log")).toContainText("Progress: 2/2");
    await expect(dialog.getByTestId("todds-summary")).toHaveText("Finished 1 mod.");
    await expect(dialog.getByRole("button", { name: "Done" })).toBeVisible();

    const args = await toddsArgs(app.sandbox);
    expect(args).toBe(`-f BC1 -af BC7 -on -vf -fs -ss Textures -t -p ${listFile(app)}`);
    const folders = await toddsFolders(app.sandbox);
    expect(folders).toHaveLength(1);
    expect(folders[0]).toMatch(/test-mod-a$/);

    await dialog.getByRole("button", { name: "Done" }).click();
    await expect(dialog).toBeHidden();
  });

  test("deleting optimized textures asks first and runs the clean preset", async ({ app }) => {
    await openMenu(app, LOCAL);
    await menuItem(app, "Delete optimized textures…").click();

    const confirm = app.page.getByRole("alertdialog");
    await expect(confirm.getByTestId("clean-textures-list")).toContainText("Test Mod A");
    await confirm.getByRole("button", { name: "Delete textures" }).click();

    const dialog = toddsDialog(app, "Delete optimized textures");
    await expect(dialog.getByTestId("todds-summary")).toHaveText("Finished 1 mod.");
    expect(await toddsArgs(app.sandbox)).toBe(`-cl -o -ss Textures -t -p ${listFile(app)}`);
  });

  test("cancelling the confirmation runs nothing", async ({ app }) => {
    await openMenu(app, LOCAL);
    await menuItem(app, "Delete optimized textures…").click();
    await app.page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click();

    await expect(app.page.getByRole("alertdialog")).toBeHidden();
    await expect(toddsDialog(app, /textures/i)).toBeHidden();
    await expect(toddsArgs(app.sandbox)).rejects.toThrow();
  });

  test("the toolbar optimizes every active mod", async ({ app }) => {
    await chooseMenuItem(app.page, "Tools", "Textures", "Optimize active mods");

    const dialog = toddsDialog(app, "Optimize textures");
    await expect(dialog.getByTestId("todds-summary")).toHaveText("Finished 4 mods.");
    expect(await toddsFolders(app.sandbox)).toHaveLength(4);
  });

  test("overwrite and dry run are options saved in Settings", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Textures");
    const settings = settingsDialog(app.page);
    await expect(settings.getByTestId("todds-status")).toHaveText("Installed");
    await settings.getByRole("checkbox", { name: /Overwrite existing/ }).check();
    await settings.getByRole("checkbox", { name: /Dry run/ }).check();
    await expect(settings.getByRole("checkbox", { name: /Dry run/ })).toBeChecked();
    await app.page.keyboard.press("Escape");
    await expect(settings).toBeHidden();

    await openMenu(app, LOCAL);
    await menuItem(app, "Optimize textures").click();

    const dialog = toddsDialog(app, "Optimize textures (dry run)");
    await expect(dialog.getByTestId("todds-summary")).toHaveText("Dry run finished for 1 mod.");
    const args = await toddsArgs(app.sandbox);
    expect(args).toBe(`-f BC1 -af BC7 -o -vf -fs -ss Textures -v -dr ${listFile(app)}`);
  });

  test("optimizing every mod goes over the installed mods, not only the active ones", async ({
    app,
  }) => {
    await chooseMenuItem(app.page, "Tools", "Textures", "Optimize all mods");

    const dialog = toddsDialog(app, "Optimize textures");
    await expect(dialog.getByTestId("todds-summary")).toHaveText(/Finished \d+ mods\./);
    const folders = await toddsFolders(app.sandbox);
    expect(folders.length).toBeGreaterThan(4);
    expect(folders.some((folder) => folder.endsWith("test-mod-a"))).toBe(true);
    expect(folders.some((folder) => folder.endsWith("1000000001"))).toBe(true);
  });

  test("a custom preset replaces the default one when optimizing", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Textures");
    const settings = settingsDialog(app.page);
    await settings.getByRole("button", { name: "Advanced" }).click();
    await settings
      .getByRole("textbox", { name: "Custom todds arguments" })
      .fill("-f BC7 -ss Sprites -o");
    // Leaving the arguments box saves it too, and that answer can briefly put the box back,
    // which `check()` would report as no change.
    await settings.getByRole("checkbox", { name: /custom preset/ }).click();
    await expect(settings.getByRole("checkbox", { name: /custom preset/ })).toBeChecked();
    await app.page.keyboard.press("Escape");

    await openMenu(app, LOCAL);
    await menuItem(app, "Optimize textures").click();
    await expect(toddsDialog(app, "Optimize textures").getByTestId("todds-summary")).toHaveText(
      "Finished 1 mod.",
    );
    expect(await toddsArgs(app.sandbox)).toBe(`-f BC7 -ss Sprites -o -p ${listFile(app)}`);
  });

  test("a custom preset with no arguments can't be saved", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Textures");
    const settings = settingsDialog(app.page);
    await settings.getByRole("button", { name: "Advanced" }).click();
    // The box is put back when the save is refused, so `check()` would see no change.
    await settings.getByRole("checkbox", { name: /custom preset/ }).click();

    await expect(app.page.getByText(/needs at least one argument/)).toBeVisible();
    await expect(settings.getByRole("checkbox", { name: /custom preset/ })).not.toBeChecked();
  });
});

const GAME = "steam-library/steamapps/common/RimWorld";
const ORPHANS = {
  local: `${GAME}/Mods/test-mod-a/Textures/Orphan.dds`,
  workshop: "steam-library/steamapps/workshop/content/294100/1000000001/Textures/Orphan.dds",
  official: `${GAME}/Data/Core/Textures/Orphan.dds`,
  paired: `${GAME}/Mods/test-mod-a/Textures/Paired.dds`,
  png: `${GAME}/Mods/test-mod-a/Textures/Paired.png`,
};
const ORPHAN_FILES = Object.fromEntries(Object.values(ORPHANS).map((path) => [path, "x"]));

async function exists(app: App, path: string): Promise<boolean> {
  return stat(join(app.sandbox.root, ...path.split("/"))).then(
    () => true,
    () => false,
  );
}

test.describe("orphan textures", () => {
  test.use({ seedFiles: ORPHAN_FILES });

  test("are kept unless Settings says to delete them", async ({ app }) => {
    await expect(app.page.getByTestId("active-list")).toBeVisible();
    await app.page.waitForTimeout(500);
    expect(await exists(app, ORPHANS.local)).toBe(true);
  });

  test.describe("with delete on startup on", () => {
    test.use({
      seedFiles: {
        ...ORPHAN_FILES,
        "oxisort/todds.json": JSON.stringify({ delete_orphans_on_start: true }),
      },
    });

    test("only the .dds without a .png of local and Workshop mods go", async ({ app }) => {
      await expect(app.page.getByText("Deleted 2 orphan .dds textures")).toBeVisible();
      expect(await exists(app, ORPHANS.local)).toBe(false);
      expect(await exists(app, ORPHANS.workshop)).toBe(false);
      expect(await exists(app, ORPHANS.paired)).toBe(true);
      expect(await exists(app, ORPHANS.official)).toBe(true);
    });
  });
});
