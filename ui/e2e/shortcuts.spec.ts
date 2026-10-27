import { readFile } from "node:fs/promises";

import type { Page } from "@playwright/test";

import { expect, test } from "./app";
import { INITIAL_ACTIVE, activeIds } from "./sandbox";
import { listIds, modRow } from "./ui";

const INACTIVE_MOD = "test.mod.oddcase";

function list(page: Page, name: "active" | "inactive") {
  return page.getByTestId(`${name}-list`);
}

test("Enter and Space move the selected mods to the other list", async ({ app }) => {
  const { page } = app;
  await modRow(page, "inactive", INACTIVE_MOD).click();
  await page.keyboard.press("Enter");
  await expect(modRow(page, "active", INACTIVE_MOD)).toBeVisible();
  await expect(modRow(page, "inactive", INACTIVE_MOD)).toHaveCount(0);

  await modRow(page, "active", "test.mod.a").click();
  await modRow(page, "active", "test.mod.workshop").click({ modifiers: ["Control"] });
  await page.keyboard.press("Space");
  await expect.poll(() => listIds(page, "inactive")).toEqual(["test.mod.a", "test.mod.workshop"]);
  // The selection stays in the list, on the mod that took the moved ones' place.
  await expect(modRow(page, "active", "ludeon.rimworld.biotech")).toHaveAttribute(
    "data-selected",
    "true",
  );
});

test("Up and Down move the selection and Shift extends it", async ({ app }) => {
  const { page } = app;
  await modRow(page, "active", INITIAL_ACTIVE[0]).click();
  await page.keyboard.press("ArrowDown");
  await expect(modRow(page, "active", INITIAL_ACTIVE[1])).toHaveAttribute("data-selected", "true");
  await expect(modRow(page, "active", INITIAL_ACTIVE[0])).toHaveAttribute("data-selected", "false");

  await page.keyboard.press("Shift+ArrowDown");
  await page.keyboard.press("Shift+ArrowDown");
  const selected = list(page, "active").locator('[data-selected="true"]');
  await expect(selected).toHaveCount(3);
  await page.keyboard.press("Shift+ArrowUp");
  await expect(selected).toHaveCount(2);
});

test("Left and Right switch the focus between the lists", async ({ app }) => {
  const { page } = app;
  await modRow(page, "active", INITIAL_ACTIVE[0]).click();
  await page.keyboard.press("ArrowLeft");
  await expect(list(page, "inactive")).toBeFocused();
  await expect(modRow(page, "inactive", INACTIVE_MOD)).toHaveAttribute("data-selected", "true");

  await page.keyboard.press("ArrowRight");
  await expect(list(page, "active")).toBeFocused();
  await expect(list(page, "active").locator('[data-selected="true"]')).toHaveCount(1);
});

test("Delete asks before deleting the selected local mods", async ({ app }) => {
  const { page } = app;
  await modRow(page, "active", "test.mod.workshop").click();
  await page.keyboard.press("Delete");
  await expect(page.getByTestId("delete-list")).toHaveCount(0);

  await modRow(page, "active", "test.mod.a").click();
  await page.keyboard.press("Delete");
  await expect(page.getByTestId("delete-list")).toContainText("Test Mod A");
});

test("Ctrl+S saves the list", async ({ app }) => {
  const { page } = app;
  await modRow(page, "inactive", INACTIVE_MOD).click();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Control+S");
  await expect(page.getByText("Saved 5 active mods")).toBeVisible();
  const saved = activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"));
  expect(saved).toEqual([...INITIAL_ACTIVE, INACTIVE_MOD]);
});

test("Ctrl+F focuses the search of the list that has the focus", async ({ app }) => {
  const { page } = app;
  await modRow(page, "inactive", INACTIVE_MOD).click();
  await page.keyboard.press("Control+F");
  await expect(list(page, "inactive").getByPlaceholder("Search…")).toBeFocused();

  await modRow(page, "active", INITIAL_ACTIVE[0]).click();
  await page.keyboard.press("Control+F");
  await expect(list(page, "active").getByPlaceholder("Search…")).toBeFocused();
});

test("the list keys do nothing while typing in the search", async ({ app }) => {
  const { page } = app;
  await modRow(page, "inactive", INACTIVE_MOD).click();
  const search = list(page, "inactive").getByPlaceholder("Search…");
  await search.click();
  await page.keyboard.type("odd");
  for (const key of ["Enter", "Space", "Delete", "ArrowLeft", "ArrowDown"]) {
    await page.keyboard.press(key);
  }
  await expect(search).toBeFocused();
  await expect(search).toHaveValue("odd ");
  await expect(page.getByTestId("delete-list")).toHaveCount(0);
  await expect.poll(() => listIds(page, "active")).toEqual(INITIAL_ACTIVE);
});
