import { rm } from "node:fs/promises";
import { dirname, join } from "node:path";

import { expect, test } from "./app";
import { button } from "./ui";

test("folders menu lists the sandbox's known folders and supports the keyboard", async ({
  app,
}) => {
  const trigger = button(app.page, "Folders");
  await trigger.focus();
  await trigger.press("Enter");
  const menu = app.page.getByRole("menu");
  for (const label of [
    "Game folder",
    "Game config",
    "Logs",
    "Mods: official",
    "Mods: local",
    "Mods: workshop",
    "Oxisort config",
  ]) {
    await expect(menu.getByRole("menuitem", { name: label, exact: true })).toBeVisible();
  }
  await expect(menu.getByRole("menuitem")).toHaveCount(7);
  await menu.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: "Game folder", exact: true })).toBeFocused();
  await menu.press("Escape");
  await expect(menu).toBeHidden();
  await expect(trigger).toBeFocused();
});

test("reopening the menu omits a known folder removed from disk", async ({ app }) => {
  await button(app.page, "Folders").click();
  await expect(app.page.getByRole("menuitem", { name: "Mods: local" })).toBeVisible();
  await app.page.keyboard.press("Escape");
  await rm(join(app.sandbox.gameDir, "Mods"), { recursive: true });
  await rm(dirname(app.sandbox.modsConfigPath), { recursive: true });
  await button(app.page, "Folders").click();
  const menu = app.page.getByRole("menu");
  await expect(menu.getByRole("menuitem", { name: "Oxisort config" })).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "Mods: local" })).toHaveCount(0);
  await expect(menu.getByRole("menuitem", { name: "Game config" })).toHaveCount(0);
  await expect(menu.getByRole("menuitem", { name: "Logs" })).toBeVisible();
  await expect(menu.getByRole("menuitem")).toHaveCount(5);
});

test("a folder removed while the menu is open reports a file error", async ({ app }) => {
  await button(app.page, "Folders").click();
  const local = app.page.getByRole("menuitem", { name: "Mods: local" });
  await expect(local).toBeVisible();
  await rm(join(app.sandbox.gameDir, "Mods"), { recursive: true });
  await local.click();
  await expect(app.page.locator("[data-sonner-toast]")).toContainText("unavailable");
});
