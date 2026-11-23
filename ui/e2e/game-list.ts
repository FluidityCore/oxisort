import { writeFile } from "node:fs/promises";

import { expect, type App } from "./app";
import { modsConfigXml } from "./sandbox";
import { button } from "./ui";

/**
 * Changes the game's ModsConfig.xml from outside, as the game's own mod menu does, and rescans.
 * Oxisort keeps its own active list and only adopts such a change once it published that file
 * itself, so this saves the current list first.
 */
export async function changeGameList(app: App, active: string[]): Promise<void> {
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText(/^Saved \d+ active mods$/)).toBeVisible();
  await writeFile(app.sandbox.modsConfigPath, modsConfigXml(active), "utf8");
  await button(app.page, "Rescan").click();
}
