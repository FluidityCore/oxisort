import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import type { Catalog } from "./catalog-server";
import { addMod } from "./sandbox";
import { button, listIds, modRow } from "./ui";

const TARGET = "test.mod.workshop";
const TRANSLATION = "test.mod.workshop-es";

/** The Workshop item of the fixture mod `test.mod.workshop` is 1000000001. */
const CATALOG: Catalog = {
  version: 1,
  database: {
    "1000000001": { name: "Test Workshop Mod", packageId: TARGET },
    "5001": {
      name: "Workshop ES",
      packageId: TRANSLATION,
      tags: [{ tag: "Translation" }],
      dependencies: { "1000000001": ["Test Workshop Mod", ""] },
    },
  },
};

/** An installed (inactive) translation of an active mod; the catalog is only cached if given. */
async function withTranslation(app: App, catalog: Catalog | null) {
  await addMod(app.sandbox, "workshop-es", { name: "Workshop ES", packageId: TRANSLATION });
  if (catalog) {
    const folder = join(app.sandbox.configDir, "rimworld");
    await mkdir(folder, { recursive: true });
    await writeFile(join(folder, "catalog.json"), JSON.stringify(catalog), "utf8");
  }
  await button(app.page, "Rescan").click();
  await expect(modRow(app.page, "inactive", TRANSLATION)).toBeVisible();
}

const statusToggle = (app: App) => button(app.page, "Show translation status");
const addButton = (app: App) => button(app.page, "Add translations");

test("the status marks the mod that has an installed translation", async ({ app }) => {
  await withTranslation(app, CATALOG);
  await expect(app.page.getByTestId("translation-icon")).toHaveCount(0);

  await statusToggle(app).click();
  const icon = modRow(app.page, "active", TARGET).getByTestId("translation-icon");
  await expect(icon).toHaveAttribute("aria-label", "Translations: Workshop ES");
  await expect(app.page.getByTestId("translation-icon")).toHaveCount(1);

  await statusToggle(app).click();
  await expect(app.page.getByTestId("translation-icon")).toHaveCount(0);
});

test("Add translations activates the translation right after its target", async ({ app }) => {
  await withTranslation(app, CATALOG);
  const before = await listIds(app.page, "active");

  await addButton(app).click();
  await expect(app.page.getByText("Added 1 translation", { exact: true })).toBeVisible();
  const expected = [...before];
  expected.splice(before.indexOf(TARGET) + 1, 0, TRANSLATION);
  expect(await listIds(app.page, "active")).toEqual(expected);
  await expect(modRow(app.page, "inactive", TRANSLATION)).toHaveCount(0);
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();

  await addButton(app).click();
  await expect(app.page.getByText("No translations to add", { exact: true })).toBeVisible();
});

test("without the Workshop database the status and Add translations say it is needed", async ({
  app,
}) => {
  await withTranslation(app, null);
  await statusToggle(app).click();
  await expect(app.page.getByTestId("translation-bar")).toContainText("Settings > Databases");
  await expect(app.page.getByTestId("translation-icon")).toHaveCount(0);

  await addButton(app).click();
  await expect(app.page.getByText(/Needs the Workshop database/)).toHaveCount(2);
  await expect(modRow(app.page, "inactive", TRANSLATION)).toBeVisible();
});
