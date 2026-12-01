import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { EDITOR_SCRIPT, FAKE_EDITOR, editorArgs } from "./editor";
import { chooseMenuItem, modRow, openLogTab, settingsDialog, settingsTab } from "./ui";

const LOCAL = "test.mod.a";

test.use({ dialogFile: EDITOR_SCRIPT, seedFiles: { [EDITOR_SCRIPT]: FAKE_EDITOR } });

async function openMenu(app: App) {
  await modRow(app.page, "active", LOCAL).click({ button: "right" });
  await expect(app.page.getByRole("menu")).toBeVisible();
}

async function openLog(app: App) {
  await openLogTab(app.page);
  await expect(app.page.getByLabel("Log file")).toHaveValue("Player.log");
}

/** Sets the editor up in Settings with the picked program and these arguments. */
async function setUpEditor(app: App, args: string) {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Application");
  const dialog = settingsDialog(app.page);
  await dialog.getByRole("button", { name: "Browse…" }).click();
  await expect(dialog.getByLabel("Editor program")).toHaveValue(
    join(app.sandbox.root, EDITOR_SCRIPT),
  );
  await dialog.getByLabel("Editor arguments").fill(args);
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect.poll(async () => (await savedEditor(app)).editor_args).toBe(args);
}

async function savedEditor(app: App): Promise<{ editor_path: string | null; editor_args: string }> {
  return JSON.parse(await readFile(join(app.sandbox.configDir, "app.json"), "utf8"));
}

test("without an editor the mod menu and the log don't offer to open in it", async ({ app }) => {
  await openMenu(app);
  await expect(app.page.getByRole("menuitem", { name: "Open folder" })).toBeVisible();
  await expect(app.page.getByRole("menuitem", { name: "Open in editor" })).toHaveCount(0);
  await app.page.keyboard.press("Escape");

  await openLog(app);
  await app.page.getByRole("button", { name: "More actions" }).click();
  await expect(app.page.getByRole("menuitem", { name: "Refresh" })).toBeVisible();
  await expect(app.page.getByRole("menuitem", { name: "Open in editor" })).toHaveCount(0);
});

test("the mod's folder opens in the editor with the saved arguments", async ({ app }) => {
  await setUpEditor(app, '--goto "%path%" -r');
  const saved = await savedEditor(app);
  expect(saved.editor_path).toBe(join(app.sandbox.root, EDITOR_SCRIPT));
  expect(saved.editor_args).toBe('--goto "%path%" -r');

  await openMenu(app);
  await app.page.getByRole("menuitem", { name: "Open in editor" }).click();
  const folder = join(app.sandbox.gameDir, "Mods", "test-mod-a");
  await expect
    .poll(() => editorArgs(app.sandbox).catch(() => []))
    .toEqual(["--goto", folder, "-r"]);
});

test("the log opens in the editor with the path last", async ({ app }) => {
  await setUpEditor(app, "--new-window");
  await openLog(app);
  await app.page.getByRole("button", { name: "More actions" }).click();
  await app.page.getByRole("menuitem", { name: "Open in editor" }).click();
  await expect
    .poll(() => editorArgs(app.sandbox).catch(() => []))
    .toEqual(["--new-window", join(app.sandbox.logDir, "Player.log")]);
});

test("removing the editor hides the option again", async ({ app }) => {
  await setUpEditor(app, "");
  await openMenu(app);
  await expect(app.page.getByRole("menuitem", { name: "Open in editor" })).toBeVisible();
  await app.page.keyboard.press("Escape");

  await chooseMenuItem(app.page, "File", "Settings…");

  await settingsTab(app.page, "Application");
  const dialog = settingsDialog(app.page);
  await dialog.getByRole("button", { name: "Remove editor" }).click();
  const confirmation = app.page.getByRole("alertdialog", { name: "Remove the editor?" });
  await confirmation.getByRole("button", { name: "Remove editor" }).click();
  await expect(app.page.getByText("Editor removed")).toBeVisible();
  // Escape goes to the confirmation while it is still closing, not to Settings behind it.
  await expect(confirmation).toBeHidden();
  await app.page.keyboard.press("Escape");
  await expect(settingsDialog(app.page)).toBeHidden();
  expect((await savedEditor(app)).editor_path).toBeNull();

  await openMenu(app);
  await expect(app.page.getByRole("menuitem", { name: "Open in editor" })).toHaveCount(0);
});
