import { writeFile } from "node:fs/promises";

import { expect, type App } from "./app";
import { INITIAL_ACTIVE, addMod, modsConfigXml } from "./sandbox";
import { button } from "./ui";

/** The game's list names an uninstalled mod, and an installed mod needs another one. */
export async function withMissingMods(app: App) {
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

export function missingDialog(app: App) {
  return app.page.getByRole("dialog", { name: "Missing mods" });
}

export async function openMissingDialog(app: App) {
  await withMissingMods(app);
  await button(app.page, "2 missing").click();
  await expect(missingDialog(app)).toBeVisible();
}
