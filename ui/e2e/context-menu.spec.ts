import { access } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, addMod } from "./sandbox";
import { listIds, modRow } from "./ui";

const LOCAL = "test.mod.a";
const WORKSHOP = "test.mod.workshop";

function selected(app: App, list: "active" | "inactive", id: string) {
  return modRow(app.page, list, id);
}

async function openMenu(app: App, id: string) {
  await modRow(app.page, "active", id).click({ button: "right" });
  await expect(app.page.getByRole("menu")).toBeVisible();
}

function menuItem(app: App, name: string | RegExp) {
  return app.page.getByRole("menuitem", { name });
}

test("Ctrl toggles and Shift selects a range within a list", async ({ app }) => {
  const [first, second, third, fourth] = INITIAL_ACTIVE;
  await selected(app, "active", first).click();
  await selected(app, "active", third).click({ modifiers: ["Shift"] });
  for (const id of [first, second, third]) {
    await expect(selected(app, "active", id)).toHaveAttribute("data-selected", "true");
  }
  await expect(selected(app, "active", fourth)).toHaveAttribute("data-selected", "false");

  await selected(app, "active", second).click({ modifiers: ["Control"] });
  await expect(selected(app, "active", second)).toHaveAttribute("data-selected", "false");
  await expect(selected(app, "active", third)).toHaveAttribute("data-selected", "true");

  await selected(app, "active", fourth).click();
  await expect(selected(app, "active", first)).toHaveAttribute("data-selected", "false");
  await expect(selected(app, "active", fourth)).toHaveAttribute("data-selected", "true");
});

test("the menu deactivates every selected mod", async ({ app }) => {
  await selected(app, "active", LOCAL).click();
  await selected(app, "active", WORKSHOP).click({ modifiers: ["Control"] });
  await openMenu(app, WORKSHOP);
  await menuItem(app, "Deactivate").click();

  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(expect.arrayContaining([LOCAL, WORKSHOP]));
  const active = await listIds(app.page, "active");
  expect(active).not.toContain(LOCAL);
  expect(active).not.toContain(WORKSHOP);
});

test("right-clicking a mod outside the selection selects it first", async ({ app }) => {
  await selected(app, "active", LOCAL).click();
  await selected(app, "active", WORKSHOP).click({ modifiers: ["Control"] });
  await openMenu(app, INITIAL_ACTIVE[0]);
  await expect(selected(app, "active", INITIAL_ACTIVE[0])).toHaveAttribute("data-selected", "true");
  await expect(selected(app, "active", LOCAL)).toHaveAttribute("data-selected", "false");
  await expect(menuItem(app, "Copy id")).toBeVisible();
});

test("Copy ids puts the selected ids on the clipboard", async ({ app }) => {
  await app.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await selected(app, "active", LOCAL).click();
  await selected(app, "active", WORKSHOP).click({ modifiers: ["Control"] });
  await openMenu(app, LOCAL);
  await menuItem(app, "Copy ids").click();
  await expect(app.page.getByText("Copied ids to the clipboard")).toBeVisible();

  const text = await app.page.evaluate(() => navigator.clipboard.readText());
  expect(text.split(/\r?\n/)).toEqual([LOCAL, WORKSHOP]);
});

test("Copy URL and Open web page only show for mods with a web page", async ({ app }) => {
  await app.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await openMenu(app, "ludeon.rimworld");
  await expect(menuItem(app, /Copy URL/)).toHaveCount(0);
  await expect(menuItem(app, "Open web page")).toHaveCount(0);
  await app.page.keyboard.press("Escape");

  await openMenu(app, LOCAL);
  await expect(menuItem(app, "Open web page")).toBeVisible();
  await menuItem(app, "Copy URL").click();
  const text = await app.page.evaluate(() => navigator.clipboard.readText());
  expect(text).toBe("https://example.test/test-mod-a");
});

test("official and workshop mods can't be deleted", async ({ app }) => {
  for (const id of ["ludeon.rimworld", WORKSHOP]) {
    await openMenu(app, id);
    await expect(menuItem(app, "Copy id")).toBeVisible();
    await expect(menuItem(app, /^Delete…$/)).toHaveCount(0);
    await app.page.keyboard.press("Escape");
  }
  // A mixed selection offers to delete only what can be.
  await selected(app, "active", LOCAL).click();
  await selected(app, "active", WORKSHOP).click({ modifiers: ["Control"] });
  await openMenu(app, LOCAL);
  await menuItem(app, /^Delete…$/).click();
  const list = app.page.getByTestId("delete-list");
  await expect(list.getByRole("listitem")).toHaveCount(1);
  await expect(list).toContainText("Test Mod A");
});

test("deleting a local mod asks, rescans and removes its folder", async ({ app }) => {
  await addMod(app.sandbox, "doomed", { name: "Doomed Mod", packageId: "test.mod.doomed" });
  await app.page.getByRole("button", { name: "Rescan" }).click();
  const row = modRow(app.page, "inactive", "test.mod.doomed");
  await expect(row).toBeVisible();
  const folder = join(app.sandbox.gameDir, "Mods", "doomed");

  await row.click({ button: "right" });
  await menuItem(app, /^Delete…$/).click();
  await expect(app.page.getByTestId("delete-list")).toContainText("Doomed Mod");
  await app.page.getByRole("button", { name: "Cancel" }).click();
  await access(folder);

  await row.click({ button: "right" });
  await menuItem(app, /^Delete…$/).click();
  await app.page.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(app.page.getByText("to the recycle bin")).toBeVisible();
  await expect(row).toHaveCount(0);
  await expect(access(folder)).rejects.toThrow();
});
