import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds } from "./sandbox";
import { activeRows, button, dividerRow, dragTo, listIds, modRow } from "./ui";

const [CORE, LOCAL, WORKSHOP, BIOTECH] = INITIAL_ACTIVE;

test.use({ dialogFile: "modlist.xml" });

/** Adds a divider above `above` (the selected mod) and names it. */
async function addDivider(app: App, above: string, name: string) {
  await modRow(app.page, "active", above).click();
  await button(app.page, "Add divider").click();
  await dividerRow(app.page, "New divider").getByText("New divider").dblclick();
  await app.page.getByLabel("Divider name").fill(name);
  await app.page.getByLabel("Divider name").press("Enter");
  await expect(dividerRow(app.page, name)).toBeVisible();
}

async function save(app: App) {
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();
}

function notesFile(app: App): string {
  return join(app.sandbox.configDir, "rimworld", "list-notes.json");
}

test("a divider is added, renamed and saved without touching the game's list", async ({ app }) => {
  await addDivider(app, LOCAL, "Graphics");
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
  await expect
    .poll(() => activeRows(app.page))
    .toEqual([CORE, "divider:Graphics", LOCAL, WORKSHOP, BIOTECH]);

  await save(app);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
  const xml = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(xml)).toEqual(INITIAL_ACTIVE);
  expect(xml).not.toContain("Graphics");
  const saved = JSON.parse(await readFile(notesFile(app), "utf8")) as {
    dividers: { name: string; after_mod_id: string | null }[];
  };
  expect(saved.dividers).toMatchObject([{ name: "Graphics", after_mod_id: CORE }]);
});

test("a saved divider is back in place after a rescan", async ({ app }) => {
  await addDivider(app, WORKSHOP, "Content");
  await save(app);

  await button(app.page, "Rescan").click();
  await expect
    .poll(() => activeRows(app.page))
    .toEqual([CORE, LOCAL, "divider:Content", WORKSHOP, BIOTECH]);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("a divider can be deleted and dragged like a mod", async ({ app }) => {
  await addDivider(app, LOCAL, "Graphics");
  await dragTo(app.page, dividerRow(app.page, "Graphics"), modRow(app.page, "active", WORKSHOP));
  await expect
    .poll(() => activeRows(app.page))
    .toEqual([CORE, LOCAL, WORKSHOP, "divider:Graphics", BIOTECH]);

  await dividerRow(app.page, "Graphics").hover();
  await dividerRow(app.page, "Graphics").getByRole("button", { name: "Delete Graphics" }).click();
  await expect.poll(() => activeRows(app.page)).toEqual(INITIAL_ACTIVE);
});

test("a collapsed divider hides the mods up to the next one", async ({ app }) => {
  await addDivider(app, LOCAL, "First");
  await addDivider(app, BIOTECH, "Second");
  await dividerRow(app.page, "First").getByRole("button", { name: "Collapse First" }).click();
  await expect
    .poll(() => activeRows(app.page))
    .toEqual([CORE, "divider:First", "divider:Second", BIOTECH]);

  await dividerRow(app.page, "First").getByRole("button", { name: "Expand First" }).click();
  await expect
    .poll(() => activeRows(app.page))
    .toEqual([CORE, "divider:First", LOCAL, WORKSHOP, "divider:Second", BIOTECH]);
});

test("sorting keeps a divider after its mod", async ({ app }) => {
  await addDivider(app, WORKSHOP, "Content");
  await button(app.page, "Sort").click();
  // Sorted: core, biotech, workshop, a. The divider stays after test.mod.a, now last.
  await expect
    .poll(() => activeRows(app.page))
    .toEqual([CORE, BIOTECH, WORKSHOP, LOCAL, "divider:Content"]);
});

test("dividers never reach the inactive list, the export or the report", async ({ app }) => {
  await addDivider(app, LOCAL, "Graphics");
  await expect(app.page.getByTestId("inactive-list").getByTestId("divider-row")).toHaveCount(0);
  await expect.poll(() => listIds(app.page, "inactive")).toEqual(["test.mod.oddcase"]);

  await button(app.page, "Export").click();
  await expect(app.page.getByText(`Exported ${INITIAL_ACTIVE.length} mods`)).toBeVisible();
  const exported = await readFile(join(app.sandbox.root, "modlist.xml"), "utf8");
  expect(activeIds(exported)).toEqual(INITIAL_ACTIVE);
  expect(exported).not.toContain("Graphics");

  await app.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await button(app.page, "More list actions").click();
  await app.page.getByRole("menuitem", { name: "Copy to clipboard" }).click();
  await expect(app.page.getByText("to the clipboard")).toBeVisible();
  const report = await app.page.evaluate(() => navigator.clipboard.readText());
  expect(report).not.toContain("Graphics");
  expect(report.split(/\r?\n/)).toHaveLength(INITIAL_ACTIVE.length + 1);
});

test("the mod menu adds a divider above or below a mod", async ({ app }) => {
  await modRow(app.page, "active", LOCAL).click({ button: "right" });
  await app.page.getByRole("menuitem", { name: "Add divider below" }).click();
  await expect
    .poll(() => activeRows(app.page))
    .toEqual([CORE, LOCAL, "divider:New divider", WORKSHOP, BIOTECH]);
});
