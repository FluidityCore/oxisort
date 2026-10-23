import { expect, test } from "./app";
import { INITIAL_ACTIVE } from "./sandbox";
import { button, listIds, modRow } from "./ui";

test("starts from the game's active list in its order", async ({ app }) => {
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
  await expect.poll(() => listIds(app.page, "inactive")).toEqual(["test.mod.oddcase"]);
});

test("Sort puts official content first and dependencies before dependents", async ({ app }) => {
  await button(app.page, "Sort").click();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld", "ludeon.rimworld.biotech", "test.mod.workshop", "test.mod.a"]);
});

test("double-click moves a mod between the lists", async ({ app }) => {
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();

  await modRow(app.page, "active", "test.mod.oddcase").dblclick();
  await expect(modRow(app.page, "inactive", "test.mod.oddcase")).toBeVisible();
});
