import { rm } from "node:fs/promises";
import { dirname, join } from "node:path";

import { expect, test } from "./app";
import { menuBarItem, menuItem } from "./ui";

test("folders menu lists the sandbox's known folders and supports the keyboard", async ({
  app,
}) => {
  const trigger = menuBarItem(app.page, "File");
  await trigger.focus();
  await trigger.press("Enter");
  const file = app.page.getByRole("menu", { name: "File", exact: true });
  const folders = file.getByRole("menuitem", { name: "Folders", exact: true });
  await folders.focus();
  await folders.press("ArrowRight");
  const menu = app.page.getByRole("menu", { name: "Folders", exact: true });
  for (const label of [
    "Game folder",
    "Game config",
    "Logs",
    "Mods: Official",
    "Mods: Local",
    "Mods: Workshop",
    "Oxisort config",
    "Oxisort logs",
  ]) {
    await expect(menu.getByRole("menuitem", { name: label, exact: true })).toBeVisible();
  }
  await expect(menu.getByRole("menuitem")).toHaveCount(8);
  await menu.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: "Game folder", exact: true })).toBeFocused();
  await app.page.keyboard.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: "Game config", exact: true })).toBeFocused();
  await app.page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(file).toBeHidden();
  await expect(trigger).toBeFocused();
});

test("reopening the menu omits a known folder removed from disk", async ({ app }) => {
  await expect(await menuItem(app.page, "File", "Folders", "Mods: Local")).toBeVisible();
  await app.page.keyboard.press("Escape");
  await rm(join(app.sandbox.gameDir, "Mods"), { recursive: true });
  await rm(dirname(app.sandbox.modsConfigPath), { recursive: true });
  await expect(await menuItem(app.page, "File", "Folders", "Oxisort config")).toBeVisible();
  const menu = app.page.getByRole("menu", { name: "Folders", exact: true });
  await expect(menu.getByRole("menuitem", { name: "Mods: Local" })).toHaveCount(0);
  await expect(menu.getByRole("menuitem", { name: "Game config" })).toHaveCount(0);
  await expect(menu.getByRole("menuitem", { name: "Logs", exact: true })).toBeVisible();
  await expect(menu.getByRole("menuitem")).toHaveCount(6);
});

test("a folder removed while the menu is open reports a file error", async ({ app }) => {
  const local = await menuItem(app.page, "File", "Folders", "Mods: Local");
  await expect(local).toBeVisible();
  await rm(join(app.sandbox.gameDir, "Mods"), { recursive: true });
  await local.click();
  await expect(
    app.page.locator("[data-sonner-toast]").filter({ hasText: "unavailable" }),
  ).toBeVisible();
});
