import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { INITIAL_ACTIVE, activeIds, addMod, modsConfigXml } from "./sandbox";
import { button, listIds, modRow } from "./ui";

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

test("Append adds only new installed mods at the end and lists missing ones", async ({ app }) => {
  const file = modsConfigXml(["test.mod.a", "test.mod.oddcase", "test.mod.gone"]);
  await writeFile(join(app.sandbox.root, "modlist.xml"), file, "utf8");

  await button(app.page, "More list actions").click();
  await app.page.getByRole("menuitem", { name: "Append from file" }).click();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual([...INITIAL_ACTIVE, "test.mod.oddcase"]);
  await expect(app.page.getByText("Appended 1 mods")).toBeVisible();
  await expect(app.page.getByText("aren't installed: test.mod.gone")).toBeVisible();
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
});

test("Copy to clipboard reports the active list with names, urls and missing mods", async ({
  app,
}) => {
  await addMod(app.sandbox, "linked", {
    name: "Linked Mod",
    packageId: "test.mod.linked",
    url: "https://example.test/linked",
  });
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(modRow(app.page, "inactive", "test.mod.linked")).toBeVisible();
  await modRow(app.page, "inactive", "test.mod.linked").dblclick();
  await expect(modRow(app.page, "active", "test.mod.linked")).toBeVisible();

  await app.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await button(app.page, "More list actions").click();
  await app.page.getByRole("menuitem", { name: "Copy to clipboard" }).click();
  await expect(app.page.getByText("to the clipboard")).toBeVisible();

  const text = await app.page.evaluate(() => navigator.clipboard.readText());
  // Windows turns the report's newlines into CRLF on the clipboard.
  const lines = text.split(/\r?\n/);
  expect(lines[0]).toBe(`Mod list: ${INITIAL_ACTIVE.length + 1} mods`);
  expect(lines).toContain("Linked Mod - https://example.test/linked {packageid: test.mod.linked}");
  expect(lines).toHaveLength(INITIAL_ACTIVE.length + 2);
});
