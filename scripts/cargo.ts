/** What the build scripts in this folder share about cargo and Tauri. */
import { execFileSync } from "node:child_process";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
// Run cargo where Tauri does, so a relative CARGO_TARGET_DIR means the same.
export const APP_DIR = join(ROOT, "src-tauri");

// Tauri sets TAURI_ENV_PLATFORM for its hooks, plus TAURI_ENV_DEBUG=true only
// for debug builds. Run by hand, build debug.
export const release =
  process.env.TAURI_ENV_PLATFORM !== undefined && process.env.TAURI_ENV_DEBUG !== "true";

/** Runs cargo in the app folder, with `--release` when Tauri builds a release. */
export function cargoBuild(args: string[]): void {
  execFileSync("cargo", ["build", ...args, ...(release ? ["--release"] : [])], {
    cwd: APP_DIR,
    stdio: "inherit",
  });
}

/** The `target/<profile>` folder cargo builds into. */
export function profileDir(): string {
  const metadata = execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
    cwd: APP_DIR,
    encoding: "utf8",
  });
  const targetDir: string = JSON.parse(metadata).target_directory;
  return join(targetDir, release ? "release" : "debug");
}
