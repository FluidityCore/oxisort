import type { Locator } from "@playwright/test";

import { expect, test, type App } from "./app";
import { listIds, modRow } from "./ui";

const FILTER_NAME = "Recently updated";

function inactiveList(app: App): Locator {
  return app.page.getByTestId("inactive-list");
}

async function sortBy(app: App, field: string) {
  await inactiveList(app).getByLabel("Sort by").selectOption({ label: field });
}

async function reverse(app: App) {
  await inactiveList(app)
    .getByRole("button", { name: /^(Ascending|Descending)$/ })
    .click();
}

/** Moves `test.mod.a` and `test.mod.workshop` out, so the inactive list holds three mods. */
async function deactivateTwo(app: App) {
  await modRow(app.page, "active", "test.mod.a").dblclick();
  await modRow(app.page, "active", "test.mod.workshop").dblclick();
  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(["test.mod.oddcase", "test.mod.a", "test.mod.workshop"]);
}

test("the inactive list can be sorted by name descending and by author", async ({ app }) => {
  await deactivateTwo(app);

  await reverse(app);
  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(["test.mod.workshop", "test.mod.a", "test.mod.oddcase"]);

  // Alice & Bob, then Test Author; a mod without an author goes last either way.
  await sortBy(app, "Author");
  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(["test.mod.a", "test.mod.workshop", "test.mod.oddcase"]);
  await reverse(app);
  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(["test.mod.workshop", "test.mod.a", "test.mod.oddcase"]);
});

test("the chosen order is kept when mods are activated and deactivated", async ({ app }) => {
  await deactivateTwo(app);
  await reverse(app);
  const descending = ["test.mod.workshop", "test.mod.a", "test.mod.oddcase"];
  await expect.poll(() => listIds(app.page, "inactive")).toEqual(descending);

  await modRow(app.page, "inactive", "test.mod.a").dblclick();
  await expect(modRow(app.page, "active", "test.mod.a")).toBeVisible();
  await modRow(app.page, "active", "test.mod.a").dblclick();
  await expect(modRow(app.page, "inactive", "test.mod.a")).toBeVisible();
  await expect.poll(() => listIds(app.page, "inactive")).toEqual(descending);
});

test("sorting by modification date puts the mod with old files first, or last when reversed", async ({
  app,
}) => {
  await deactivateTwo(app);
  await sortBy(app, "Modified");
  await expect.poll(async () => (await listIds(app.page, "inactive"))[0]).toBe("test.mod.a");
  await reverse(app);
  await expect.poll(async () => (await listIds(app.page, "inactive")).at(-1)).toBe("test.mod.a");
});

test("sorting by the Workshop update time puts mods Steam never updated last", async ({ app }) => {
  await deactivateTwo(app);
  // test.mod.workshop was updated before test.mod.a's Workshop copy; test.mod.oddcase isn't on the Workshop.
  await sortBy(app, "Updated on the Workshop");
  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(["test.mod.workshop", "test.mod.a", "test.mod.oddcase"]);
  await reverse(app);
  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(["test.mod.a", "test.mod.workshop", "test.mod.oddcase"]);
});

test("the recently updated filter shows touched mods and hides old ones", async ({ app }) => {
  const toggle = app.page
    .getByTestId("active-list")
    .getByRole("group", { name: "Filters" })
    .getByRole("button", { name: FILTER_NAME });
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  // test.mod.a's files are 30 days old, and the Workshop updated test.mod.workshop long ago
  // although its files were just copied; the official mods have no Workshop time.
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld", "ludeon.rimworld.biotech"]);

  await toggle.click();
  await expect.poll(() => listIds(app.page, "active")).toContain("test.mod.a");
});
