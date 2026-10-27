import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds, backups, modsConfigXml } from "./sandbox";
import { button } from "./ui";

const SORTED_WITHOUT_CORE = ["test.mod.workshop", "test.mod.a", "ludeon.rimworld.biotech"];

function dialog(app: App) {
  return app.page.getByRole("alertdialog", { name: "Official content is missing" });
}

/** The install's base game folder is damaged: it still looks like RimWorld, but Core can't be read. */
async function withoutCore(app: App) {
  await writeFile(
    join(app.sandbox.gameDir, "Data", "Core", "About", "About.xml"),
    "<broken",
    "utf8",
  );
  await button(app.page, "Rescan").click();
  await expect(app.page.getByText("aren't installed: ludeon.rimworld")).toBeVisible();
}

test("saving without the base game warns, and Cancel leaves the file alone", async ({ app }) => {
  await withoutCore(app);

  await button(app.page, /^Save/).click();
  await expect(dialog(app)).toBeVisible();
  await expect(dialog(app).getByText(/aren't installed: ludeon\.rimworld\./)).toBeVisible();

  await dialog(app).getByRole("button", { name: "Cancel" }).click();
  await expect(dialog(app)).toHaveCount(0);
  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(saved).toBe(modsConfigXml(INITIAL_ACTIVE));
  expect(await backups(app.sandbox)).toHaveLength(0);
});

test("Save anyway writes the list without the base game", async ({ app }) => {
  await withoutCore(app);
  await button(app.page, "Sort").click();

  await app.page.keyboard.press("Control+S");
  await expect(dialog(app)).toBeVisible();
  await dialog(app).getByRole("button", { name: "Save anyway" }).click();

  await expect(app.page.getByText(/^Saved \d+ active mods$/)).toBeVisible();
  const saved = activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"));
  // The missing base game stays in the list: it is only missing from disk.
  expect(saved).toContain("ludeon.rimworld");
  expect(saved).toEqual(expect.arrayContaining(SORTED_WITHOUT_CORE));
  await expect(dialog(app)).toHaveCount(0);
});

test("an active expansion that isn't installed warns too", async ({ app }) => {
  await writeFile(
    app.sandbox.modsConfigPath,
    modsConfigXml([...INITIAL_ACTIVE, "ludeon.rimworld.royalty"]),
    "utf8",
  );
  await button(app.page, "Rescan").click();
  await expect(app.page.getByText("aren't installed: ludeon.rimworld.royalty")).toBeVisible();

  await button(app.page, /^Save/).click();
  await expect(
    dialog(app).getByText(/aren't installed: ludeon\.rimworld\.royalty\./),
  ).toBeVisible();
  await dialog(app).getByRole("button", { name: "Save anyway" }).click();
  await expect(app.page.getByText(/^Saved \d+ active mods$/)).toBeVisible();
});

test("a complete install saves without asking", async ({ app }) => {
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();
  await expect(dialog(app)).toHaveCount(0);
});
