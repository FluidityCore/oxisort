import { execSync } from "node:child_process";

import { E2E_TARGET_DIR, REPO_ROOT } from "./paths";

/**
 * Builds the debug app once per run into its own target dir, so `cargo test`
 * can't overwrite it. Set E2E_SKIP_BUILD=1 to reuse the last build.
 */
export default function globalSetup() {
  if (process.env.E2E_SKIP_BUILD === "1") return;
  execSync("bun run tauri build --debug --no-bundle", {
    cwd: REPO_ROOT,
    stdio: "inherit",
    env: { ...process.env, CARGO_TARGET_DIR: E2E_TARGET_DIR },
  });
}
