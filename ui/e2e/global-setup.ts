import { execFileSync, execSync } from "node:child_process";

import { E2E_TARGET_DIR, REPO_ROOT } from "./paths";

/** Whether an Oxisort process is running (`oxisort.exe` on Windows). */
function oxisortIsRunning(): boolean {
  try {
    if (process.platform === "win32") {
      const out = execFileSync("tasklist", ["/FI", "IMAGENAME eq oxisort.exe", "/NH"], {
        encoding: "utf8",
      });
      return out.toLowerCase().includes("oxisort.exe");
    }
    execFileSync("pgrep", ["-x", "oxisort"], { stdio: "ignore" });
    return true;
  } catch {
    // pgrep exits non-zero when nothing matches.
    return false;
  }
}

/**
 * Builds the debug app once per run into its own target dir, so `cargo test`
 * can't overwrite it. Set E2E_SKIP_BUILD=1 to reuse the last build.
 *
 * Fails fast, before building, if an Oxisort process is already running: a dev
 * app or another e2e run moves the real mouse and breaks the drag specs.
 */
export default function globalSetup() {
  if (oxisortIsRunning()) {
    throw new Error(
      "Oxisort is already running (a dev app or another e2e run). Close it and run the e2e suite again.",
    );
  }
  if (process.env.E2E_SKIP_BUILD === "1") return;
  execSync("bun run tauri build --debug --no-bundle", {
    cwd: REPO_ROOT,
    stdio: "inherit",
    env: { ...process.env, CARGO_TARGET_DIR: E2E_TARGET_DIR },
  });
}
