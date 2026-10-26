import { join } from "node:path";

import { expect, test, type App } from "./app";
import { toddsArgs, toddsFolders } from "./todds";
import { button, modRow } from "./ui";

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
    await button(app.page, "Settings").click();
    const dialog = app.page.getByRole("dialog", { name: "Settings" });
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
    await button(app.page, "Textures").click();
    await app.page.getByRole("menuitem", { name: "Optimize active mods" }).click();

    const dialog = toddsDialog(app, "Optimize textures");
    await expect(dialog.getByTestId("todds-summary")).toHaveText("Finished 4 mods.");
    expect(await toddsFolders(app.sandbox)).toHaveLength(4);
  });

  test("overwrite and dry run are options saved in Settings", async ({ app }) => {
    await button(app.page, "Settings").click();
    const settings = app.page.getByRole("dialog", { name: "Settings" });
    await expect(settings.getByTestId("todds-status")).toHaveText("Installed");
    await settings.getByRole("checkbox", { name: /Overwrite existing/ }).check();
    await settings.getByRole("checkbox", { name: /Dry run/ }).check();
    await settings.getByRole("button", { name: "Save todds options" }).click();
    await expect(app.page.getByText("todds options saved")).toBeVisible();
    await app.page.keyboard.press("Escape");
    await expect(settings).toBeHidden();

    await openMenu(app, LOCAL);
    await menuItem(app, "Optimize textures").click();

    const dialog = toddsDialog(app, "Optimize textures (dry run)");
    await expect(dialog.getByTestId("todds-summary")).toHaveText("Dry run finished for 1 mod.");
    const args = await toddsArgs(app.sandbox);
    expect(args).toBe(`-f BC1 -af BC7 -o -vf -fs -ss Textures -v -dr ${listFile(app)}`);
  });
});
