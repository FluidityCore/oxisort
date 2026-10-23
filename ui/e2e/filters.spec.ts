import type { Page } from "@playwright/test";

import { expect, test } from "./app";
import { INITIAL_ACTIVE } from "./sandbox";
import { listIds, modRow } from "./ui";

function filterButton(page: Page, list: "active" | "inactive", name: string) {
  return page
    .getByTestId(`${list}-list`)
    .getByRole("group", { name: "Filters" })
    .getByRole("button", { name, exact: true });
}

test("a source filter narrows the list and can be turned off", async ({ app }) => {
  await filterButton(app.page, "active", "workshop").click();
  await expect.poll(() => listIds(app.page, "active")).toEqual(["test.mod.workshop"]);
  await expect(app.page.getByTestId("active-list").getByTestId("list-count")).toHaveText("(1 / 4)");

  await filterButton(app.page, "active", "official").click();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.workshop", "ludeon.rimworld.biotech"]);

  await filterButton(app.page, "active", "workshop").click();
  await filterButton(app.page, "active", "official").click();
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
});

test("the errors filter shows only mods with errors", async ({ app }) => {
  // Without its dependency, test.mod.a has an error.
  await modRow(app.page, "active", "test.mod.workshop").dblclick();
  await filterButton(app.page, "active", "Errors").click();
  await expect(filterButton(app.page, "active", "Errors")).toHaveAttribute("aria-pressed", "true");
  await expect.poll(() => listIds(app.page, "active")).toEqual(["test.mod.a"]);
});

test("mods can still be moved by double-click while a list is filtered", async ({ app }) => {
  await filterButton(app.page, "inactive", "local").click();
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();
  await expect.poll(() => listIds(app.page, "inactive")).toEqual([]);
});
