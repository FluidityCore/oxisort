import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { INITIAL_ACTIVE, activeIds, modsConfigXml } from "./sandbox";
import { button, listIds } from "./ui";

test.use({ dialogFile: "modlist.xml" });

test("Export writes the active list to a mod list file", async ({ app }) => {
  await button(app.page, "Export").click();
  await expect(app.page.getByText(`Exported ${INITIAL_ACTIVE.length} mods`)).toBeVisible();
  const xml = await readFile(join(app.sandbox.root, "modlist.xml"), "utf8");
  expect(activeIds(xml)).toEqual(INITIAL_ACTIVE);
});

test("Import replaces the active list and warns about missing mods", async ({ app }) => {
  const file = modsConfigXml(["ludeon.rimworld", "test.mod.oddcase", "test.mod.gone"]);
  await writeFile(join(app.sandbox.root, "modlist.xml"), file, "utf8");

  await button(app.page, "Import").click();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.oddcase"]);
  await expect(app.page.getByText("aren't installed: test.mod.gone")).toBeVisible();
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
});
