import { join, resolve } from "node:path";

/** Repository root (this file lives in `ui/e2e`). */
export const REPO_ROOT = resolve(import.meta.dirname, "..", "..");

/** Debug build with the frontend embedded, produced by global setup. */
export const APP_EXE = join(REPO_ROOT, "target", "debug", "oxisort.exe");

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
