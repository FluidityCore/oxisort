/**
 * Writes `latest.json`, the manifest the app's updater reads from
 * `releases/latest/download/latest.json`, for the release tagged `v<version>`.
 *
 * Run by the Release workflow after `bun run build` with
 * `src-tauri/tauri.updater.conf.json`, which signs the installers (`.sig`
 * next to each). Each installer updates its own kind of install: the per-user
 * NSIS one by default, the MSI for all-users installs.
 *
 *   bun scripts/updater-manifest.ts <version>
 */
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const BUNDLE_DIR = join(ROOT, "target", "release", "bundle");
const REPOSITORY = "https://github.com/FluidityCore/oxisort";

const version = process.argv[2];
if (!version) throw new Error("usage: bun scripts/updater-manifest.ts <version>");

/** The signed installer in `bundle/<kind>/`, as the updater expects it. */
function platform(kind: "nsis" | "msi", extension: string) {
  const dir = join(BUNDLE_DIR, kind);
  const file = readdirSync(dir).find((name) => name.endsWith(extension));
  if (!file) throw new Error(`no ${extension} installer in ${dir}`);
  return {
    signature: readFileSync(join(dir, `${file}.sig`), "utf8").trim(),
    url: `${REPOSITORY}/releases/download/v${version}/${file}`,
  };
}

const nsis = platform("nsis", ".exe");
const manifest = {
  version,
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": nsis,
    "windows-x86_64-nsis": nsis,
    "windows-x86_64-msi": platform("msi", ".msi"),
  },
};
writeFileSync(join(BUNDLE_DIR, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
