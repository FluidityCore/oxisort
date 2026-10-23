import { expect, test } from "./app";
import { INITIAL_ACTIVE } from "./sandbox";
import { dragTo, listIds, modRow } from "./ui";

test("dragging an inactive mod onto an active one inserts it at that position", async ({ app }) => {
  await dragTo(
    app.page,
    modRow(app.page, "inactive", "test.mod.oddcase"),
    modRow(app.page, "active", "test.mod.workshop"),
  );
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual([
      "ludeon.rimworld",
      "test.mod.a",
      "test.mod.oddcase",
      "test.mod.workshop",
      "ludeon.rimworld.biotech",
    ]);
  await expect.poll(() => listIds(app.page, "inactive")).toEqual([]);
});

test("dragging into the empty part of the active list appends the mod", async ({ app }) => {
  await dragTo(
    app.page,
    modRow(app.page, "inactive", "test.mod.oddcase"),
    app.page.getByTestId("active-list"),
    "bottom",
  );
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual([...INITIAL_ACTIVE, "test.mod.oddcase"]);
});

test("dragging an active mod to the inactive list deactivates it", async ({ app }) => {
  await dragTo(
    app.page,
    modRow(app.page, "active", "test.mod.a"),
    app.page.getByTestId("inactive-list"),
    "bottom",
  );
  await expect(modRow(app.page, "inactive", "test.mod.a")).toBeVisible();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(INITIAL_ACTIVE.filter((id) => id !== "test.mod.a"));
});

test("dragging within the active list reorders it", async ({ app }) => {
  await dragTo(
    app.page,
    modRow(app.page, "active", "ludeon.rimworld.biotech"),
    modRow(app.page, "active", "ludeon.rimworld"),
  );
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld.biotech", "ludeon.rimworld", "test.mod.a", "test.mod.workshop"]);
});
