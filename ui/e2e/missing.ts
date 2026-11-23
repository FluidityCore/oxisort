import { expect, type App } from "./app";
import { changeGameList } from "./game-list";
import { INITIAL_ACTIVE, addMod } from "./sandbox";
import { button } from "./ui";

/** The game's list names an uninstalled mod, and an installed mod needs another one. */
export async function withMissingMods(app: App) {
  await addMod(app.sandbox, "needy", {
    name: "Needy Mod",
    packageId: "test.mod.needy",
    dependency: "test.mod.absent",
  });
  await changeGameList(app, [...INITIAL_ACTIVE, "test.mod.gone", "test.mod.needy"]);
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
