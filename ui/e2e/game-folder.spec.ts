import { cp } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { readSettings } from "./sandbox";
import { chooseMenuItem } from "./ui";

test("a folder that isn't RimWorld is rejected and not saved", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Game folder" }).fill(app.sandbox.root);
  await dialog.getByRole("button", { name: "Save folder" }).click();

  await expect(dialog).toContainText("is not a RimWorld folder");
  await expect(dialog.getByRole("textbox", { name: "Game folder" })).toHaveAttribute(
    "aria-invalid",
    "true",
  );
  expect((await readSettings(app.sandbox)).game_dir).toBe(app.sandbox.gameDir);
});

test("a valid folder is saved and rescanned", async ({ app }) => {
  const other = join(app.sandbox.root, "other-install", "RimWorld");
  await cp(app.sandbox.gameDir, other, { recursive: true });

  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Game folder" }).fill(other);
  await dialog.getByRole("button", { name: "Save folder" }).click();
  await expect(app.page.getByText(/Game folder saved|Using auto-detection/)).toBeVisible();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(app.page.getByRole("banner")).toContainText(other);
  expect((await readSettings(app.sandbox)).game_dir).toBe(other);
});

test("Use auto-detection clears the saved folder", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  await expect(dialog.getByRole("textbox", { name: "Game folder" })).toHaveValue(
    app.sandbox.gameDir,
  );
  await dialog.getByRole("button", { name: "Use auto-detection" }).click();
  await expect(app.page.getByText(/Game folder saved|Using auto-detection/)).toBeVisible();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect.poll(async () => (await readSettings(app.sandbox)).game_dir).toBeNull();
});

test("the folder placeholder names the game", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const input = app.page.getByRole("dialog").getByRole("textbox", { name: "Game folder" });
  await expect(input).toHaveAttribute("placeholder", "Folder where RimWorld is installed");
});
