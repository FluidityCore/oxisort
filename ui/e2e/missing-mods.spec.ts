import { readFile, writeFile } from "node:fs/promises";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds, addMod, modsConfigXml } from "./sandbox";
import { button } from "./ui";

const ACTIVE = [...INITIAL_ACTIVE, "test.mod.needy"];

/** The game's list names an uninstalled mod, and an installed mod needs another one. */
async function withMissingMods(app: App) {
  await addMod(app.sandbox, "needy", {
    name: "Needy Mod",
    packageId: "test.mod.needy",
    dependency: "test.mod.absent",
  });
  await writeFile(
    app.sandbox.modsConfigPath,
    modsConfigXml([...INITIAL_ACTIVE, "test.mod.gone", "test.mod.needy"]),
    "utf8",
  );
  await button(app.page, "Rescan").click();
  await expect(app.page.getByText("aren't installed: test.mod.gone")).toBeVisible();
}

function missingDialog(app: App) {
  return app.page.getByRole("dialog", { name: "Missing mods" });
}

async function openMissingDialog(app: App) {
  await withMissingMods(app);
  await button(app.page, "2 missing").click();
  await expect(missingDialog(app)).toBeVisible();
}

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
