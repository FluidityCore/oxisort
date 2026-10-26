import { readdir } from "node:fs/promises";

import { expect, test, type App } from "./app";
import { CONFIG_FILES, openedUrls } from "./sandbox";
import { button, chooseMenuItem, modRow } from "./ui";

async function openTroubleshooting(app: App) {
  await chooseMenuItem(app.page, "Tools", "Troubleshooting");
  const dialog = app.page.getByRole("dialog", { name: "Troubleshooting" });
  await expect(dialog).toBeVisible();
  return dialog;
}

function configFiles(app: App): Promise<string[]> {
  return readdir(app.sandbox.configFolder);
}

test("resetting mod settings moves only the mods' files to the trash", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset mod settings" }).click();

  const confirm = app.page.getByRole("alertdialog");
  await expect(confirm.getByTestId("reset-files")).toContainText("Mod_TestMod_Settings.xml");
  await expect(confirm).toContainText("These 2 files");
  await confirm.getByRole("button", { name: "Move to trash" }).click();

  await expect(app.page.getByText("Moved 2 files to the trash")).toBeVisible();
  expect((await configFiles(app)).sort()).toEqual(
    ["KeyPrefs.xml", "ModsConfig.xml", "Prefs.xml"].sort(),
  );
  await expect(dialog.getByRole("button", { name: "Reset mod settings" })).toHaveCount(0);
  await expect(dialog.getByRole("button", { name: "Reset game settings" })).toBeVisible();
});

test("cancelling the confirmation keeps the files", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset mod settings" }).click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click();
  expect(await configFiles(app)).toEqual(expect.arrayContaining(CONFIG_FILES.mods));
});

test("resetting game settings removes them and scans the game again", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset game settings" }).click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Move to trash" }).click();

  await expect(app.page.getByText("Moved 3 files to the trash")).toBeVisible();
  expect((await configFiles(app)).sort()).toEqual([...CONFIG_FILES.mods].sort());
  await expect(dialog).toHaveCount(0);
  // The game no longer has an active list to save into.
  await expect(button(app.page, "Save")).toBeDisabled();
});

test("resetting game settings asks before discarding unsaved changes", async ({ app }) => {
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Reset game settings" }).click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Move to trash" }).click();

  const discard = app.page.getByRole("alertdialog", { name: "Discard unsaved changes?" });
  await discard.getByRole("button", { name: "Keep editing" }).click();
  await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();
});

test("Verify game files opens Steam's validate page", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await dialog.getByRole("button", { name: "Verify game files through Steam" }).click();
  await expect(app.page.getByText("Steam is verifying the game files")).toBeVisible();
  expect(await openedUrls(app.sandbox)).toEqual(["steam://validate/294100"]);
});

test("the dialog can open the config folder", async ({ app }) => {
  const dialog = await openTroubleshooting(app);
  await expect(dialog.getByRole("button", { name: "Open config folder" })).toBeEnabled();
});
