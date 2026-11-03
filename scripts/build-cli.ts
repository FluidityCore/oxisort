/**
 * Builds `oxisort-cli` (src-tauri/src/bin/oxisort-cli.rs) before a bundle.
 *
 * Tauri runs this as part of `beforeBuildCommand`. On Windows it stages the
 * exe in `src-tauri/gen/cli/`, where `src-tauri/tauri.bundle.conf.json` takes
 * it from to install it next to `oxisort.exe`; the installers add that folder
 * to the PATH so agents can call `oxisort-cli` from any terminal.
 */
import { copyFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { APP_DIR, cargoBuild, profileDir } from "./cargo";

const STAGE_DIR = join(APP_DIR, "gen", "cli");
const CLI_FILE = "oxisort-cli.exe";

const staged = join(STAGE_DIR, CLI_FILE);

// The CLI is a bin of the app package, whose build script (tauri-build) checks
// the bundle's resources exist, this one included: stage a placeholder first.
mkdirSync(STAGE_DIR, { recursive: true });
if (!existsSync(staged)) writeFileSync(staged, "");

cargoBuild(["-p", "oxisort", "--bin", "oxisort-cli"]);

if (process.platform === "win32") {
  copyFileSync(join(profileDir(), CLI_FILE), staged);
}
