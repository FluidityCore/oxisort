import { access, readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { addMod, readSettings } from "./sandbox";
import { button, chooseMenuItem, settingsDialog, settingsTab } from "./ui";

const DUPLICATE = "test.mod.dupe";

/** The same mod in two local folders; `dup-a` sorts first, so it's the copy in use. */
async function withDuplicate(app: App) {
  for (const folder of ["dup-a", "dup-b"]) {
    await addMod(app.sandbox, folder, { name: "Dupe Mod", packageId: DUPLICATE });
  }
  await button(app.page, "Rescan").click();
}

function modsFolder(app: App, folder: string): string {
  return join(app.sandbox.gameDir, "Mods", folder);
}

function groupOf(app: App, id: string) {
  return app.page.locator(`[data-testid="duplicate-group"][data-mod-id="${id}"]`);
}

test("choosing the Workshop copy persists and saves the game's duplicate id", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", /^Duplicate mods…/);
  const group = groupOf(app, "test.mod.a");
  const workshop = group.getByRole("radio", { name: /1000000002/ });
  // The radio follows the copy the backend reports, so it flips after a round trip.
  await workshop.click();
  await expect(workshop).toBeChecked();
  await expect(group.getByTestId("duplicate-copy").first()).toContainText("Workshop");
  await app.page.keyboard.press("Escape");
  await button(app.page, "Save").click();
  await expect
    .poll(() => readFile(app.sandbox.modsConfigPath, "utf8"))
    .toContain("<li>test.mod.a_steam</li>");
  await button(app.page, "Rescan").click();
  await chooseMenuItem(app.page, "Mods", /^Duplicate mods…/);
  await expect(group.getByRole("radio", { name: /1000000002/ })).toBeChecked();
  const local = group.getByRole("radio", { name: /test-mod-a/ });
  await local.click();
  await expect(local).toBeChecked();
  await app.page.keyboard.press("Escape");
  await button(app.page, "Save").click();
  await expect
    .poll(() => readFile(app.sandbox.modsConfigPath, "utf8"))
    .not.toContain("test.mod.a_steam");
});

test("the duplicates panel lists every copy and deleting one leaves a single copy", async ({
  app,
}) => {
  await withDuplicate(app);
  await chooseMenuItem(app.page, "Mods", /^Duplicate mods…/);
  const dialog = app.page.getByRole("dialog", { name: "Duplicate mods" });
  const group = groupOf(app, DUPLICATE);

  await expect(group.getByTestId("duplicate-copy")).toHaveCount(2);
  await expect(group.getByTestId("duplicate-copy").first()).toContainText("In use");
  await expect(group.getByTestId("duplicate-copy").first()).toContainText(/Modified/);
  // The Workshop copy of the fixture mod can't be deleted.
  const workshop = groupOf(app, "test.mod.a").getByRole("checkbox", { name: /294100/ });
  await expect(workshop).toBeDisabled();

  await group.getByRole("checkbox", { name: /dup-b/ }).check();
  await dialog.getByRole("button", { name: "Delete selected (1)" }).click();
  await expect(app.page.getByTestId("delete-folders-list")).toContainText("dup-b");
  await app.page.getByRole("button", { name: "Delete", exact: true }).click();

  await expect(app.page.getByText("to the recycle bin")).toBeVisible();
  await expect(group).toHaveCount(0);
  await expect(access(modsFolder(app, "dup-b"))).rejects.toThrow();
  await access(modsFolder(app, "dup-a"));
});

test("a duplicate panel opens by itself after a scan when the setting is on", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Sorting");
  const settings = settingsDialog(app.page);
  const review = settings.getByRole("checkbox", { name: "Review them after each scan" });
  await review.click();
  await expect(review).toBeChecked();
  await expect
    .poll(async () => (await readSettings(app.sandbox)).review_integrity_after_scan)
    .toBe(true);
  await app.page.keyboard.press("Escape");

  await button(app.page, "Rescan").click();
  await expect(app.page.getByRole("dialog", { name: "Duplicate mods" })).toBeVisible();
});

test("the unreadable panel lists the broken mods, and ignoring one hides it", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", /^Unreadable mods…/);
  const dialog = app.page.getByRole("dialog", { name: "Unreadable mods" });
  const rows = dialog.getByTestId("unreadable-row");
  await expect(rows).toHaveCount(3);
  const broken = rows.filter({ hasText: "no-package-id" });
  await expect(broken).toContainText("missing <packageId>");

  await broken.getByRole("button", { name: "Ignore" }).click();
  await expect(rows).toHaveCount(2);
  await expect(broken).toHaveCount(0);
  const saved = await readSettings(app.sandbox);
  expect(saved.ignored_unreadable).toHaveLength(1);

  // The choice outlives a scan, and the issues panel agrees with it.
  await app.page.keyboard.press("Escape");
  await button(app.page, "Rescan").click();
  await expect(app.page.getByRole("button", { name: /2 unreadable/ })).toBeVisible();

  await chooseMenuItem(app.page, "Mods", /^Unreadable mods…/);
  await dialog.getByRole("button", { name: "Show 1 ignored" }).click();
  await expect(rows).toHaveCount(3);
});

test("an unreadable mod's folder can be deleted", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", /^Unreadable mods…/);
  const dialog = app.page.getByRole("dialog", { name: "Unreadable mods" });
  const folder = modsFolder(app, "no-about");

  await dialog.getByRole("checkbox", { name: /no-about/ }).check();
  await dialog.getByRole("button", { name: "Delete selected (1)" }).click();
  await app.page.getByRole("button", { name: "Delete", exact: true }).click();

  await expect(app.page.getByText("to the recycle bin")).toBeVisible();
  await expect(dialog.getByTestId("unreadable-row")).toHaveCount(2);
  await expect(access(folder)).rejects.toThrow();
});
