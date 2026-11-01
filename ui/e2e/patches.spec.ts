import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, modRow } from "./ui";

const DEFS = "steam-library/steamapps/common/RimWorld/Mods/test-mod-a/Defs/Guns.xml";
const GUNS = `<?xml version="1.0" encoding="utf-8"?>
<Defs>
  <ThingDef>
    <defName>Gun_Test</defName>
    <statBases><MarketValue>270</MarketValue><Mass>1.4</Mass></statBases>
  </ThingDef>
</Defs>`;
const PATCH_MOD = "oxisort.patches.default";

test.use({ seedFiles: { [DEFS]: GUNS } });

function view(app: App) {
  return app.page.getByTestId("patches-view");
}

/** Starts a new patch named `title` that targets Test Mod A. */
async function startPatch(app: App, title: string) {
  await app.page.getByRole("tab", { name: "Patches" }).click();
  await view(app).getByRole("button", { name: "New patch" }).first().click();
  await view(app).getByLabel("Name", { exact: true }).fill(title);
  await view(app).getByLabel("Add a mod by name or id").fill("Test Mod A");
  await view(app)
    .getByRole("button", { name: /Test Mod A/ })
    .click();
  await expect(view(app).getByTestId("patch-targets")).toContainText("Test Mod A");
}

test("a patch built with the assistant is checked, saved and its patch mod activated", async ({
  app,
}) => {
  await startPatch(app, "Cheaper test gun");
  await view(app)
    .getByTestId("patch-defs")
    .getByRole("button", { name: /Gun_Test/ })
    .click();
  await view(app)
    .getByTestId("patch-def-tree")
    .getByRole("button", { name: /^<MarketValue>/ })
    .click();
  await view(app).getByRole("button", { name: "Add to the patch" }).click();
  await view(app).getByRole("button", { name: "Check paths" }).click();
  await expect(view(app).getByTestId("patch-checks")).toContainText("finds 1 node");

  await view(app).getByRole("button", { name: "Save patch" }).click();
  await expect(app.page.getByText('Patch "Cheaper test gun" saved')).toBeVisible();
  await expect(view(app).getByRole("button", { name: /Cheaper test gun/ })).toContainText("OK");
  const file = join(
    app.sandbox.gameDir,
    "Mods",
    "OxisortPatches_default",
    "Patches",
    "cheaper-test-gun.xml",
  );
  const patch = await readFile(file, "utf8");
  expect(patch).toContain("PatchOperationFindMod");
  expect(patch).toContain('Defs/ThingDef[defName="Gun_Test"]/statBases/MarketValue');

  await app.page.getByRole("tab", { name: "Mods" }).click();
  await expect(modRow(app.page, "active", PATCH_MOD)).toBeVisible();
});

test("a patched mod that changes asks for review until the patch is marked reviewed", async ({
  app,
}) => {
  await startPatch(app, "Lighter test gun");
  await view(app)
    .getByRole("textbox", { name: "Operations" })
    .fill(
      '<li Class="PatchOperationReplace"><xpath>Defs/ThingDef[defName="Gun_Test"]/statBases/Mass</xpath><value><Mass>1</Mass></value></li>',
    );
  await view(app).getByRole("button", { name: "Save patch" }).click();
  await expect(app.page.getByText('Patch "Lighter test gun" saved')).toBeVisible();
  await app.page.getByRole("tab", { name: "Mods" }).click();
  await expect(modRow(app.page, "active", PATCH_MOD)).toBeVisible();
  await button(app.page, "Save").click();
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);

  await writeFile(join(app.sandbox.root, DEFS), GUNS.replace("270", "2700") + "\n<!-- updated -->");
  await button(app.page, "Rescan").click();
  await app.page.getByText("1 patch needs review after a mod changed").waitFor();
  await app.page.getByRole("button", { name: "Review", exact: true }).click();
  const item = view(app).getByRole("button", { name: /Lighter test gun/ });
  await expect(item).toContainText("Review");
  await item.click();
  await expect(view(app).getByTestId("patch-status")).toContainText("A patched mod changed");
  await view(app).getByRole("button", { name: "Mark as reviewed" }).click();
  await expect(item).toContainText("OK");
});
