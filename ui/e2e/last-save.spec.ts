import { expect, test } from "./app";
import { readSettings, writeSave } from "./sandbox";
import { chooseMenuItem, listIds, modRow, settingsTab } from "./ui";

const SAVES = "home/AppData/LocalLow/Ludeon Studios/RimWorld by Ludeon Studios/Saves";

test.use({ dialogFile: `${SAVES}/chosen.rws` });

/** A save made with part of the active list, a mod that is now inactive and one that is gone. */
const SAVED_IDS = ["ludeon.rimworld", "test.mod.a", "test.mod.oddcase", "test.mod.gone"];

async function toggleComparison(page: import("@playwright/test").Page) {
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Game");
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("checkbox", { name: "Compare the list with the latest save" }).click();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

test("the list is not compared with a save until the setting is on", async ({ app }) => {
  await writeSave(app.sandbox, "old.rws", ["ludeon.rimworld"], 600);
  await writeSave(app.sandbox, "new.rws", SAVED_IDS, 10);
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(modRow(app.page, "active", "test.mod.workshop")).toBeVisible();
  await expect(app.page.getByTestId("save-mark")).toHaveCount(0);
  await expect(app.page.getByTestId("save-counter")).toHaveCount(0);

  await toggleComparison(app.page);
  await expect.poll(async () => (await readSettings(app.sandbox)).compare_last_save).toBe(true);

  // The newest save wins: against the older one, test.mod.a would be new too.
  const mark = (list: "active" | "inactive", id: string) =>
    modRow(app.page, list, id).getByTestId("save-mark");
  await expect(mark("active", "test.mod.workshop")).toHaveText("new");
  await expect(mark("active", "ludeon.rimworld.biotech")).toHaveText("new");
  await expect(mark("inactive", "test.mod.oddcase")).toHaveText("in last save");
  await expect(mark("active", "test.mod.a")).toHaveCount(0);
  await expect(mark("active", "ludeon.rimworld")).toHaveCount(0);
  await expect(app.page.getByTestId("save-mark")).toHaveCount(3);
});

test("the counter narrows both lists to the mods that differ and back", async ({ app }) => {
  await writeSave(app.sandbox, "new.rws", SAVED_IDS, 10);
  await toggleComparison(app.page);
  const counter = app.page.getByTestId("save-counter");
  await expect(counter).toHaveText("3 differ from the last save");
  const everyone = await listIds(app.page, "active");

  await counter.click();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["test.mod.workshop", "ludeon.rimworld.biotech"]);
  await expect.poll(() => listIds(app.page, "inactive")).toEqual(["test.mod.oddcase"]);

  await counter.click();
  await expect.poll(() => listIds(app.page, "active")).toEqual(everyone);
});

test("without a save nothing is marked, and turning the setting off removes the marks", async ({
  app,
}) => {
  await toggleComparison(app.page);
  await expect(modRow(app.page, "active", "test.mod.workshop")).toBeVisible();
  await expect(app.page.getByTestId("save-mark")).toHaveCount(0);
  await expect(app.page.getByTestId("save-counter")).toHaveCount(0);

  await writeSave(app.sandbox, "new.rws", SAVED_IDS, 10);
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(app.page.getByTestId("save-counter")).toBeVisible();

  await toggleComparison(app.page);
  await expect(app.page.getByTestId("save-counter")).toHaveCount(0);
  await expect(app.page.getByTestId("save-mark")).toHaveCount(0);
  expect((await readSettings(app.sandbox)).compare_last_save).toBe(false);
});

test("Import from a save loads its mods and warns about the missing ones", async ({ app }) => {
  await writeSave(app.sandbox, "chosen.rws", SAVED_IDS);

  await chooseMenuItem(app.page, "File", "Import from a save…");
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.a", "test.mod.oddcase"]);
  await expect(app.page.getByText("aren't installed: test.mod.gone")).toBeVisible();
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
});
