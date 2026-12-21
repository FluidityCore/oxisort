import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { missingDialog, openMissingDialog, withMissingMods } from "./missing";
import { INITIAL_ACTIVE, activeIds } from "./sandbox";
import { button } from "./ui";

const ACTIVE = [...INITIAL_ACTIVE, "test.mod.needy"];

async function saved(app: App): Promise<string[]> {
  return activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"));
}

test("the panel lists missing mods and dependencies with where they come from", async ({ app }) => {
  await openMissingDialog(app);
  const dialog = missingDialog(app);

  await expect(dialog.getByText("Not installed (1)")).toBeVisible();
  await expect(dialog.getByText("test.mod.gone")).toBeVisible();
  await expect(dialog.getByText("In the active list")).toBeVisible();
  await expect(dialog.getByText("Missing dependencies (1)")).toBeVisible();
  await expect(dialog.getByText("test.mod.absent")).toBeVisible();
  await expect(dialog.getByText("Required by Needy Mod")).toBeVisible();
  await expect(dialog.getByRole("button", { name: /^Remove/ })).toHaveCount(1);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("the toast after a scan opens the panel", async ({ app }) => {
  await withMissingMods(app);
  await app.page.getByRole("button", { name: "View" }).click();
  await expect(missingDialog(app)).toBeVisible();
});

test("removing a missing mod marks the list unsaved and Save drops it", async ({ app }) => {
  await openMissingDialog(app);
  await missingDialog(app).getByRole("button", { name: "Remove test.mod.gone" }).click();
  await expect(missingDialog(app).getByText("test.mod.gone")).toHaveCount(0);
  await app.page.keyboard.press("Escape");

  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
  await expect(button(app.page, /\d+ missing/)).toHaveText("1 missing");
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 5 active mods")).toBeVisible();
  expect(await saved(app)).toEqual(ACTIVE);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("a missing mod that is kept stays in the saved list", async ({ app }) => {
  await withMissingMods(app);
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 5 active mods")).toBeVisible();
  expect(await saved(app)).toEqual([...ACTIVE, "test.mod.gone"]);
});

test("a Workshop item that now ships its mod under another id offers it in the same place", async ({
  app,
}) => {
  const item = ["steam-library", "steamapps", "workshop", "content", "294100", "1000000001"];
  const about = join(app.sandbox.root, ...item, "About", "About.xml");
  const renamed = (await readFile(about, "utf8"))
    .replace("<packageId>test.mod.workshop<", "<packageId>test.mod.workshop.renamed<")
    .replace("Test Workshop Mod", "Renamed Workshop Mod");
  await writeFile(about, renamed, "utf8");
  await button(app.page, "Rescan").click();
  await expect(app.page.getByText("aren't installed: test.mod.workshop")).toBeVisible();

  await button(app.page, "1 missing").click();
  const dialog = missingDialog(app);
  await expect(
    dialog.getByText(
      "Its Workshop item now ships Renamed Workshop Mod (test.mod.workshop.renamed) instead: the same mod under a new id.",
    ),
  ).toBeVisible();
  const replace = "Replace test.mod.workshop with the mod its Workshop item ships now";
  await dialog.getByRole("button", { name: replace }).click();
  await expect(dialog.getByText("Not installed (1)")).toHaveCount(0);
  // The fixture's Test Mod A still requires the old id.
  await expect(dialog.getByText("Required by Test Mod A")).toBeVisible();
  await app.page.keyboard.press("Escape");

  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();
  const [game, a, , biotech] = INITIAL_ACTIVE;
  expect(await saved(app)).toEqual([game, a, "test.mod.workshop.renamed", biotech]);
});
