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
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
// Run cargo where Tauri does, so a relative CARGO_TARGET_DIR means the same.
const APP_DIR = join(ROOT, "src-tauri");
const STAGE_DIR = join(APP_DIR, "gen", "steam");
const HELPER_FILE = "oxisort-steam-helper.exe";
const STEAM_API_FILE = "steam_api64.dll";

// Tauri sets TAURI_ENV_PLATFORM for its hooks, plus TAURI_ENV_DEBUG=true only
// for debug builds. Run by hand, build debug.
const release =
  process.env.TAURI_ENV_PLATFORM !== undefined && process.env.TAURI_ENV_DEBUG !== "true";

execFileSync("cargo", ["build", "-p", "oxisort-steam-helper", ...(release ? ["--release"] : [])], {
  cwd: APP_DIR,
  stdio: "inherit",
});

if (process.platform === "win32") {
  const metadata = execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
    cwd: APP_DIR,
    encoding: "utf8",
  });
  const targetDir: string = JSON.parse(metadata).target_directory;
  const profileDir = join(targetDir, release ? "release" : "debug");
  mkdirSync(STAGE_DIR, { recursive: true });
  for (const file of [HELPER_FILE, STEAM_API_FILE]) {
    copyFileSync(join(profileDir, file), join(STAGE_DIR, file));
  }
}
