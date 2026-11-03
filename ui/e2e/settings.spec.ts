import { expect, test } from "./app";
import { readSettings } from "./sandbox";
import { chooseMenuItem, settingsTab } from "./ui";

test("launch options are saved per game and loaded back", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("checkbox", { name: "Launch through Steam" }).check();
  await dialog.getByRole("textbox", { name: "Custom arguments" }).fill("-popupwindow -nolog");
  await app.page.keyboard.press("Escape");

  await expect(dialog).toBeHidden();
  await expect
    .poll(async () => (await readSettings(app.sandbox)).launch_args)
    .toBe("-popupwindow -nolog");
  const saved = await readSettings(app.sandbox);
  expect(saved.launch_via_steam).toBe(true);
  expect(saved.launch_args).toBe("-popupwindow -nolog");
  expect(saved.game_dir).toBe(app.sandbox.gameDir);

  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).toBeChecked();
  await expect(dialog.getByRole("textbox", { name: "Custom arguments" })).toHaveValue(
    "-popupwindow -nolog",
  );
});

test("saving the game folder keeps the launch options", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Custom arguments" }).fill("-nolog");
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  await chooseMenuItem(app.page, "File", "Settings…");
  await dialog.getByRole("button", { name: "Save folder" }).click();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  const saved = await readSettings(app.sandbox);
  expect(saved.launch_args).toBe("-nolog");
  expect(saved.game_dir).toBe(app.sandbox.gameDir);
});

test("the dialog starts from defaults when nothing was saved", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  const dialog = app.page.getByRole("dialog");
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).not.toBeChecked();
  await expect(dialog.getByRole("textbox", { name: "Custom arguments" })).toHaveValue("");
});
