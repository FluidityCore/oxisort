import { access } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { decryptPaste } from "./privatebin-server";
import { chooseMenuItem, listIds } from "./ui";

const DEFS = "steam-library/steamapps/common/RimWorld/Mods/test-mod-a/Defs/Guns.xml";
const GUNS = `<?xml version="1.0" encoding="utf-8"?>
<Defs>
  <ThingDef>
    <defName>Gun_Test</defName>
    <statBases><MarketValue>270</MarketValue><Mass>1.4</Mass></statBases>
  </ThingDef>
</Defs>`;
const OPERATION =
  '<li Class="PatchOperationReplace"><xpath>Defs/ThingDef[defName="Gun_Test"]/statBases/Mass</xpath><value><Mass>1</Mass></value></li>';
const TITLE = "Lighter test gun";

/** A list shared by someone whose patch targets Test Mod A and a mod this instance lacks. */
const SHARED_LIST = JSON.stringify({
  version: 1,
  game_id: "rimworld",
  mods: [{ id: "ludeon.rimworld" }, { id: "test.mod.a" }],
  patches: [
    {
      title: TITLE,
      targets: [
        { id: "test.mod.a", name: "Test Mod A" },
        { id: "test.mod.gone", name: "Gone Mod" },
      ],
      operations: OPERATION,
    },
  ],
});

test.use({ seedFiles: { [DEFS]: GUNS } });

function patchesView(app: App) {
  return app.page.getByTestId("patches-view");
}

async function savePatch(app: App) {
  await app.page.getByRole("tab", { name: "Patches" }).click();
  await patchesView(app).getByRole("button", { name: "New patch" }).first().click();
  await patchesView(app).getByLabel("Name", { exact: true }).fill(TITLE);
  await patchesView(app).getByLabel("Add a mod by name or id").fill("Test Mod A");
  await patchesView(app)
    .getByRole("button", { name: /Test Mod A/ })
    .click();
  await patchesView(app).getByRole("textbox", { name: "Operations" }).fill(OPERATION);
  await patchesView(app).getByRole("button", { name: "Save patch" }).click();
  await expect(app.page.getByText(`Patch "${TITLE}" saved`)).toBeVisible();
  await app.page.getByRole("tab", { name: "Mods" }).click();
}

type SharedDocument = {
  mods: Array<{ id: string }>;
  patches?: Array<{
    title: string;
    targets: Array<{ id: string; name: string }>;
    operations: string;
  }>;
};

/** Shares the list with tags and returns the document the app uploaded, decrypted. */
async function shareWithTags(app: App, includePatches: boolean): Promise<SharedDocument> {
  await chooseMenuItem(app.page, "File", "Share list (with tags)");
  const options = app.page.getByRole("dialog", { name: "Share list (with tags)" });
  const patches = options.getByRole("checkbox", { name: "Include the instance's mod patches" });
  await expect(patches).not.toBeChecked();
  if (includePatches) await patches.check();
  await options.getByRole("button", { name: "Share list (with tags)" }).click();
  const url = await app.page.getByTestId("shared-rentry-url").inputValue();
  const uploads = app.privateBinServer?.uploads ?? [];
  expect(uploads).toHaveLength(1);
  const key = url.split("#")[1] ?? "";
  return JSON.parse(decryptPaste(uploads[0]?.body ?? "", key)) as SharedDocument;
}

test.describe("sharing the patches with a list", () => {
  test.use({ privateBin: true });

  test("shares the patches only when asked, and not the author's patch mod", async ({ app }) => {
    await savePatch(app);
    await expect.poll(() => listIds(app.page, "active")).toContain("oxisort.patches.default");
    const shared = await shareWithTags(app, true);
    expect(shared.patches).toHaveLength(1);
    expect(shared.patches?.[0]).toMatchObject({
      title: TITLE,
      targets: [{ id: "test.mod.a", name: "Test Mod A" }],
    });
    expect(shared.patches?.[0]?.operations).toContain("PatchOperationReplace");
    expect(shared.mods.map((found) => found.id)).not.toContain("oxisort.patches.default");
  });

  test("leaves the patches out by default", async ({ app }) => {
    await savePatch(app);
    const shared = await shareWithTags(app, false);
    expect(shared.patches).toBeUndefined();
    expect(shared.mods.map((found) => found.id)).toContain("oxisort.patches.default");
  });
});

function instanceButton(app: App) {
  return app.page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("button", { name: "Instance", exact: true });
}

async function createFromLink(app: App, name: string) {
  await instanceButton(app).click();
  await app.page.getByRole("menuitem", { name: "New instance…" }).click();
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Instance name" }).fill(name);
  await dialog.getByRole("radio", { name: /A list…/ }).check();
  await dialog.getByRole("radio", { name: /Shared link/ }).check();
  await dialog.getByRole("textbox", { name: /^List link/ }).fill("https://rentry.co/example");
  await dialog.getByRole("button", { name: "Create" }).click();
  await expect(instanceButton(app)).toContainText(name);
}

test.describe("importing a list with patches into another instance", () => {
  test.use({ rentry: SHARED_LIST });

  test("installs them in the new instance's patch mod and warns about the missing mod", async ({
    app,
  }) => {
    await createFromLink(app, "From list");
    await expect(app.page.getByText(`Patches installed from the list: ${TITLE}`)).toBeVisible();
    await expect(app.page.getByText(`${TITLE} (Gone Mod)`, { exact: false })).toContainText(
      "aren't installed",
    );
    await expect
      .poll(() => listIds(app.page, "active"))
      .toEqual(["ludeon.rimworld", "test.mod.a", "oxisort.patches.fromlist"]);
    const file = join(
      app.sandbox.gameDir,
      "Mods",
      "OxisortPatches_from-list",
      "Patches",
      "lighter-test-gun.xml",
    );
    await expect(access(file)).resolves.toBeUndefined();
    await app.page.getByRole("tab", { name: "Patches" }).click();
    await expect(patchesView(app).getByRole("button", { name: new RegExp(TITLE) })).toBeVisible();
  });
});
