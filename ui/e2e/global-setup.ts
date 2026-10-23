import { execSync } from "node:child_process";

import { REPO_ROOT } from "./paths";

/** Builds the debug app once per run. Set E2E_SKIP_BUILD=1 to reuse the last build. */
export default function globalSetup() {
  if (process.env.E2E_SKIP_BUILD === "1") return;
  execSync("bun run tauri build --debug --no-bundle", { cwd: REPO_ROOT, stdio: "inherit" });
}
