import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE } from "./sandbox";
import { button, chooseMenuItem, listIds, menuItem, modRow } from "./ui";

const CORE = "ludeon.rimworld";
const BIOTECH = "ludeon.rimworld.biotech";

function unsavedDot(app: App) {
  return app.page.getByLabel("Unsaved changes");
}

function clearDialog(app: App) {
  return app.page.getByRole("alertdialog", { name: "Clear the active list?" });
}

function restoreDialog(app: App) {
  return app.page.getByRole("alertdialog", { name: "Restore the active list?" });
}

test("Clear keeps the official mods, expansions included", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Clear active list…");
  await clearDialog(app).getByRole("button", { name: "Clear", exact: true }).click();

  expect(await listIds(app.page, "active")).toEqual([CORE, BIOTECH]);
  expect(await listIds(app.page, "inactive")).toEqual(
    expect.arrayContaining(["test.mod.a", "test.mod.workshop"]),
  );
  await expect(unsavedDot(app)).toBeVisible();
});

test("Clear can also remove the expansions", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Clear active list…");
  await clearDialog(app)
    .getByRole("checkbox", { name: "Also remove the expansions (DLC)" })
    .click();
  await clearDialog(app).getByRole("button", { name: "Clear", exact: true }).click();

  expect(await listIds(app.page, "active")).toEqual([CORE]);
  await expect(modRow(app.page, "inactive", BIOTECH)).toBeVisible();
  await expect(unsavedDot(app)).toBeVisible();
});

test("cancelling the confirmation leaves the list alone", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Clear active list…");
  await clearDialog(app).getByRole("button", { name: "Cancel" }).click();

  expect(await listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
  await expect(unsavedDot(app)).toHaveCount(0);
});

test("Restore brings the list back and clears the unsaved dot", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Clear active list…");
  await clearDialog(app).getByRole("button", { name: "Clear", exact: true }).click();
  await expect(unsavedDot(app)).toBeVisible();

  await chooseMenuItem(app.page, "Mods", "Restore list…");
  await restoreDialog(app).getByRole("button", { name: "Restore", exact: true }).click();

  expect(await listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
  await expect(unsavedDot(app)).toHaveCount(0);
});

test("Restore is only available with unsaved changes, and goes back to the saved list", async ({
  app,
}) => {
  await expect(await menuItem(app.page, "Mods", "Restore list…")).toBeDisabled();
  await app.page.keyboard.press("Escape");

  await chooseMenuItem(app.page, "Mods", "Clear active list…");
  await clearDialog(app).getByRole("button", { name: "Clear", exact: true }).click();
  await button(app.page, "Save").click();
  await expect(unsavedDot(app)).toHaveCount(0);

  await modRow(app.page, "inactive", "test.mod.a").dblclick();
  await chooseMenuItem(app.page, "Mods", "Restore list…");
  await restoreDialog(app).getByRole("button", { name: "Restore", exact: true }).click();

  expect(await listIds(app.page, "active")).toEqual([CORE, BIOTECH]);
  await expect(unsavedDot(app)).toHaveCount(0);
});
