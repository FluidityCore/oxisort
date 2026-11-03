/**
 * Builds `oxisort-steam-helper` (crates/tools/steam-helper) before the app.
 *
 * Tauri runs this as part of `beforeDevCommand` and `beforeBuildCommand`, so
 * the helper lands in the same `target/<profile>` folder as `oxisort.exe`
 * (also with `CARGO_TARGET_DIR`, as the e2e build sets it). The helper's
 * build script puts `steam_api64.dll` there too.
 *
 * On Windows it also stages both files in `src-tauri/gen/steam/`, where
 * `src-tauri/tauri.bundle.conf.json` takes them from to bundle them next to
 * the installed exe.
 */
import { copyFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

import { APP_DIR, cargoBuild, profileDir } from "./cargo";

const STAGE_DIR = join(APP_DIR, "gen", "steam");
const HELPER_FILE = "oxisort-steam-helper.exe";
const STEAM_API_FILE = "steam_api64.dll";

cargoBuild(["-p", "oxisort-steam-helper"]);

if (process.platform === "win32") {
  const from = profileDir();
  mkdirSync(STAGE_DIR, { recursive: true });
  for (const file of [HELPER_FILE, STEAM_API_FILE]) {
    copyFileSync(join(from, file), join(STAGE_DIR, file));
  }
}
