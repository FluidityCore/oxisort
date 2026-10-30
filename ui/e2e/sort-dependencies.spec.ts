import { writeFile } from "node:fs/promises";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, addMod, modsConfigXml, readSettings } from "./sandbox";
import { button, chooseMenuItem, listIds, settingsTab } from "./ui";

const REVIEW_SETTING = "Review missing dependencies before sorting";

/** An active mod requires an inactive one, which requires another inactive one. */
async function withInactiveChain(app: App) {
  await addMod(app.sandbox, "dep-a", {
    name: "Dep A",
    packageId: "test.mod.dep-a",
    dependency: "test.mod.dep-b",
  });
  await addMod(app.sandbox, "dep-b", {
    name: "Dep B",
    packageId: "test.mod.dep-b",
    dependency: "test.mod.dep-c",
  });
  await addMod(app.sandbox, "dep-c", { name: "Dep C", packageId: "test.mod.dep-c" });
  await rescanWith(app, "test.mod.dep-a");
}

/** An active mod requires a mod that isn't installed. */
async function withMissingDependency(app: App) {
  await addMod(app.sandbox, "needy", {
    name: "Needy Mod",
    packageId: "test.mod.needy",
    dependency: "test.mod.absent",
  });
  await rescanWith(app, "test.mod.needy");
}

async function rescanWith(app: App, activeId: string) {
  await writeFile(app.sandbox.modsConfigPath, modsConfigXml([...INITIAL_ACTIVE, activeId]), "utf8");
  await button(app.page, "Rescan").click();
  await expect.poll(() => listIds(app.page, "active")).toContain(activeId);
}

function reviewDialog(app: App) {
  return app.page.getByRole("dialog", { name: "Missing dependencies" });
}

test("sorting without unmet dependencies sorts right away", async ({ app }) => {
  await button(app.page, "Sort").click();

  await expect(app.page.getByText("Mods sorted")).toBeVisible();
  await expect(reviewDialog(app)).toHaveCount(0);
});

test("Add selected and sort activates the inactive dependencies and sorts", async ({ app }) => {
  await withInactiveChain(app);
  await button(app.page, "Sort").click();

  const dialog = reviewDialog(app);
  await expect(dialog.getByText("Installed but inactive (2)")).toBeVisible();
  await expect(dialog.getByRole("checkbox", { name: "Activate Dep B" })).toBeChecked();
  await expect(dialog.getByRole("checkbox", { name: "Activate Dep C" })).toBeChecked();
  await expect(dialog.getByText("Required by Dep A")).toBeVisible();
  await dialog.getByRole("button", { name: "Add selected and sort" }).click();

  await expect(app.page.getByText("Mods sorted")).toBeVisible();
  await expect(dialog).toHaveCount(0);
  const active = await listIds(app.page, "active");
  const position = (id: string) => active.indexOf(`test.mod.${id}`);
  expect(position("dep-c")).toBeGreaterThanOrEqual(0);
  expect(position("dep-c")).toBeLessThan(position("dep-b"));
  expect(position("dep-b")).toBeLessThan(position("dep-a"));
  expect(await listIds(app.page, "inactive")).not.toContain("test.mod.dep-b");
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
});

test("only the dependencies left checked are activated", async ({ app }) => {
  await withInactiveChain(app);
  await button(app.page, "Sort").click();

  const dialog = reviewDialog(app);
  await dialog.getByRole("checkbox", { name: "Activate Dep C" }).uncheck();
  await dialog.getByRole("button", { name: "Add selected and sort" }).click();

  await expect(app.page.getByText("Mods sorted")).toBeVisible();
  expect(await listIds(app.page, "active")).toContain("test.mod.dep-b");
  expect(await listIds(app.page, "inactive")).toContain("test.mod.dep-c");
});

test("Sort without adding sorts and leaves the dependencies inactive", async ({ app }) => {
  await withInactiveChain(app);
  await button(app.page, "Sort").click();
  await reviewDialog(app).getByRole("button", { name: "Sort without adding" }).click();

  await expect(app.page.getByText("Mods sorted")).toBeVisible();
  await expect(reviewDialog(app)).toHaveCount(0);
  expect(await listIds(app.page, "inactive")).toEqual(
    expect.arrayContaining(["test.mod.dep-b", "test.mod.dep-c"]),
  );
});

test("a dependency that isn't installed is listed with a way to find it", async ({ app }) => {
  await withMissingDependency(app);
  await button(app.page, "Sort").click();

  const dialog = reviewDialog(app);
  await expect(dialog.getByText("Not installed (1)")).toBeVisible();
  await expect(dialog.getByText("test.mod.absent")).toBeVisible();
  await expect(dialog.getByText("Required by Needy Mod")).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Search" })).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Add selected and sort" })).toBeDisabled();

  await dialog.getByRole("button", { name: "Sort without adding" }).click();
  await expect(app.page.getByText("Mods sorted")).toBeVisible();
});

test("satisfied dependencies show only when asked", async ({ app }) => {
  await withMissingDependency(app);
  await button(app.page, "Sort").click();

  const dialog = reviewDialog(app);
  await expect(dialog.getByText(/^Already active/)).toHaveCount(0);
  await dialog.getByRole("checkbox", { name: "Show satisfied dependencies" }).check();
  await expect(dialog.getByText(/^Already active/)).toBeVisible();
  await dialog.getByRole("checkbox", { name: "Show satisfied dependencies" }).uncheck();
  await expect(dialog.getByText(/^Already active/)).toHaveCount(0);
});

test("the setting turns the review off for the game", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Sorting");
  const settings = app.page.getByRole("dialog", { name: "Settings" });
  await expect(settings.getByRole("checkbox", { name: REVIEW_SETTING })).toBeChecked();
  await settings.getByRole("checkbox", { name: REVIEW_SETTING }).uncheck();
  await expect
    .poll(async () => (await readSettings(app.sandbox)).skip_dependency_review)
    .toBe(true);
  await app.page.keyboard.press("Escape");
  await expect(settings).toBeHidden();

  await withInactiveChain(app);
  await button(app.page, "Sort").click();

  await expect(app.page.getByText("Mods sorted")).toBeVisible();
  await expect(reviewDialog(app)).toHaveCount(0);
  expect(await listIds(app.page, "inactive")).toContain("test.mod.dep-b");

  await chooseMenuItem(app.page, "File", "Settings…");

  await settingsTab(app.page, "Sorting");
  await expect(settings.getByRole("checkbox", { name: REVIEW_SETTING })).not.toBeChecked();
});
