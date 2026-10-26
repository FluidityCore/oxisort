import { readFile } from "node:fs/promises";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds } from "./sandbox";
import { button, chooseMenuItem, listIds, modRow } from "./ui";

const ODDCASE = "test.mod.oddcase";

async function save(app: App, mods: number) {
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText(`Saved ${mods} active mods`).first()).toBeVisible();
}

/** Opens the history, checks how many entries it lists, and closes it. */
async function expectEntries(app: App, count: number) {
  await chooseMenuItem(app.page, "File", "History…");
  const dialog = app.page.getByRole("dialog", { name: "History" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId("history-entry")).toHaveCount(count);
  await app.page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
}

test("History starts empty", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "History…");
  await expect(app.page.getByText("No saved lists yet")).toBeVisible();
});

test("Saving adds a snapshot only when the list changed", async ({ app }) => {
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);
  await expectEntries(app, 1);

  await save(app, INITIAL_ACTIVE.length + 1);
  await expectEntries(app, 1);

  await modRow(app.page, "active", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length);
  await expectEntries(app, 2);
});

test("Restore loads an older list without writing it to the game", async ({ app }) => {
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);
  await modRow(app.page, "active", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);

  await chooseMenuItem(app.page, "File", "History…");
  const dialog = app.page.getByRole("dialog", { name: "History" });
  const [newest, older] = await dialog.getByTestId("history-entry").all();
  await expect(newest).toContainText("+0 / -0");
  await expect(older).toContainText("+1 / -0");
  await older.getByRole("button", { name: "Restore" }).click();

  await expect(app.page.getByText(/Restored list from .*Save to apply/)).toBeVisible();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => listIds(app.page, "active")).toContain(ODDCASE);
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
  expect(activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"))).toEqual(INITIAL_ACTIVE);
});
