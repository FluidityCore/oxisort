import { join, resolve } from "node:path";

/** Repository root (this file lives in `ui/e2e`). */
export const REPO_ROOT = resolve(import.meta.dirname, "..", "..");

/** Cargo target dir reserved for the e2e build (other cargo commands never touch it). */
export const E2E_TARGET_DIR = join(REPO_ROOT, "target", "e2e");

/** Debug build with the frontend embedded, produced by global setup. */
export const APP_EXE = join(E2E_TARGET_DIR, "debug", "oxisort.exe");

/** The agents' CLI, from the same build. */
export const CLI_EXE = join(E2E_TARGET_DIR, "debug", "oxisort-cli.exe");

/** Fake Steam library shared with the RimWorld adapter's Rust tests. */
export const FIXTURE_LIBRARY = join(
  REPO_ROOT,
  "crates",
  "games",
  "rimworld",
  "tests",
  "fixtures",
  "steam-library",
);
