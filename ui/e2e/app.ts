import { spawn, type ChildProcess, execFileSync } from "node:child_process";
import { join } from "node:path";

import { test as base, expect, type Browser, type BrowserType, type Page } from "@playwright/test";

import {
  UNREACHABLE_CATALOG_URL,
  startCatalogServer,
  type Catalog,
  type CatalogServer,
} from "./catalog-server";
import { APP_EXE, REPO_ROOT } from "./paths";
import { createSandbox, removeSandbox, writeFiles, type Sandbox } from "./sandbox";
import {
  UNREACHABLE_STEAM_URL,
  startSteamApi,
  type SteamApi,
  type SteamItem,
  type SteamCollection,
} from "./steam-api";
import { UNREACHABLE_RENTRY_URL, startRentryServer, type RentryServer } from "./rentry-server";
import {
  UNREACHABLE_REPLACEMENTS_URL,
  startReplacementsServer,
  type ReplacementRule,
  type ReplacementsServer,
} from "./replacements-server";
import {
  UNREACHABLE_NO_VERSION_WARNING_URL,
  startNoVersionWarningServer,
  type NoVersionWarningServer,
} from "./no-version-warning-server";
import { NO_STEAM_REPORT, writeSteamHelper } from "./steam-helper";
import {
  UNREACHABLE_GITHUB_URL,
  startGithubApi,
  type GithubApi,
  type GithubRelease,
} from "./github-server";
import { startReleasesServer, type ReleasesServer } from "./releases-server";
import { writeSteamCmd, type SteamCmdItem } from "./steamcmd";
import { writeTodds } from "./todds";
import {
  UNREACHABLE_PRIVATEBIN_URL,
  startPrivateBinServer,
  type PrivateBinServer,
} from "./privatebin-server";

export type App = {
  page: Page;
  sandbox: Sandbox;
  /** The stand-in Steam API, when the test serves items with `steam`. */
  steamApi: SteamApi | null;
  /** The stand-in Workshop database download, when the test serves a `catalog`. */
  catalogServer: CatalogServer | null;
  /** The stand-in replacements database, when the test serves rules with `replacements`. */
  replacementsServer: ReplacementsServer | null;
  /** The stand-in No Version Warning list, when the test serves mods with `noVersionWarning`. */
  noVersionWarningServer: NoVersionWarningServer | null;
  rentryServer: RentryServer | null;
  releasesServer: ReleasesServer | null;
  /** The stand-in GitHub releases API, when the test serves releases with `githubApi`. */
  githubApi: GithubApi | null;
  /** The stand-in PrivateBin server, when the test sets `privateBin`. */
  privateBinServer: PrivateBinServer | null;
  process: ChildProcess;
  /** Asks the window to close, like clicking its native close button. */
  requestClose: () => void;
  /** Starts the app again with the same sandbox, like opening it a second time. */
  launchAnother: () => ChildProcess;
};

/** Where nothing listens, so the app never reaches the real community rules in tests. */
const UNREACHABLE_COMMUNITY_RULES_URL = "http://127.0.0.1:1/communityRules.json";

// A fresh port per launch avoids reconnecting to a WebView2 that is still exiting.
let nextPort = 9400 + Math.floor(Math.random() * 400);

function launch(
  sandbox: Sandbox,
  port: number,
  dialogFile: string | null,
  steamApiUrl: string,
  steamHelper: string,
  runningGames: string | null,
  catalogUrl: string,
  replacementsUrl: string,
  noVersionWarningUrl: string,
  rentryUrl: string,
  steamCmd: string,
  releasesUrl: string,
  todds: string,
  privateBinUrl: string,
  githubUrl: string,
  allowMultipleInstances: boolean,
): ChildProcess {
  return spawn(APP_EXE, [], {
    // Debug builds export TypeScript bindings relative to `src-tauri`.
    cwd: join(REPO_ROOT, "src-tauri"),
    env: {
      ...process.env,
      OXISORT_CONFIG_DIR: sandbox.configDir,
      OXISORT_HOME: sandbox.homeDir,
      OXISORT_STEAM_ROOT: join(sandbox.root, "steam-library"),
      OXISORT_STEAM_API_URL: steamApiUrl,
      OXISORT_STEAM_HELPER: steamHelper,
      OXISORT_OPEN_URL_LOG: sandbox.openUrlLog,
      OXISORT_CATALOG_URL: catalogUrl,
      OXISORT_COMMUNITY_RULES_URL: UNREACHABLE_COMMUNITY_RULES_URL,
      OXISORT_DIALOG_PATH: dialogFile ? join(sandbox.root, dialogFile) : "",
      OXISORT_GIT_TEST_REPO: join(sandbox.root, "repo.git"),
      OXISORT_RUNNING_GAMES: runningGames ?? "",
      OXISORT_REPLACEMENTS_URL: replacementsUrl,
      OXISORT_NO_VERSION_WARNING_URL: noVersionWarningUrl,
      OXISORT_RENTRY_URL: rentryUrl,
      OXISORT_STEAMCMD: steamCmd,
      OXISORT_RELEASES_URL: releasesUrl,
      OXISORT_TODDS: todds,
      OXISORT_PRIVATEBIN_URL: privateBinUrl,
      OXISORT_GITHUB_API_URL: githubUrl,
      OXISORT_NO_WINDOW_STATE: "1",
      OXISORT_ALLOW_MULTIPLE_INSTANCES: allowMultipleInstances ? "1" : "",
      WEBVIEW2_USER_DATA_FOLDER: join(sandbox.root, "webview"),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    },
    stdio: "ignore",
  });
}

/** Posts WM_CLOSE to the app's window: the same path as the native ✕ button. */
function postClose(pid: number): void {
  const script = `
    Add-Type 'using System; using System.Runtime.InteropServices;
      public class W { [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l); }'
    $h = (Get-Process -Id ${pid}).MainWindowHandle
    [W]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null`;
  execFileSync("powershell", ["-NoProfile", "-Command", script]);
}

async function connect(
  chromium: BrowserType,
  port: number,
): Promise<{ browser: Browser; page: Page }> {
  const deadline = Date.now() + 30_000;
  for (;;) {
    try {
      const browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
      const page = browser.contexts()[0]?.pages()[0];
      if (page) return { browser, page };
      await browser.close();
    } catch (error) {
      if (Date.now() > deadline) throw error;
    }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
}

type Options = {
  /** App-wide settings (`app.json`) present at launch, set with `test.use`. */
  appSettings: unknown;
  /** Cached community rules database, set with `test.use`. */
  communityRules: unknown;
  /** File in the sandbox that open and save dialogs answer with, skipping them. */
  dialogFile: string | null;
  /**
   * Workshop items a local stand-in for Steam's API serves. `null` points the app
   * at an unreachable address instead, so no test ever talks to the real Steam.
   * Wrapped in an object because Playwright reads a bare array as a fixture tuple.
   */
  steam: { items: SteamItem[] } | null;
  /** What the stand-in for the Steamworks helper prints (see `steam-helper.ts`). */
  steamHelperReport: unknown;
  /** Simulated process image names for the already-running warning. */
  runningGames: string | null;
  /**
   * The Workshop database a local server serves. `null` points the app at an
   * unreachable address, so no test ever downloads the real one.
   */
  catalog: Catalog | null;
  /**
   * Rules a local stand-in for the Use This Instead database serves. `null` points the
   * app at an unreachable address instead. Wrapped in an object like `steam`.
   */
  replacements: { rules: ReplacementRule[] } | null;
  /**
   * Mod ids a local stand-in for the No Version Warning list names. `null` points the app
   * at an unreachable address instead. Wrapped in an object like `steam`.
   */
  noVersionWarning: { ids: string[] } | null;
  rentry: string | null;
  collections: SteamCollection[];
  /**
   * What a stand-in SteamCMD does with each Workshop item (see `steamcmd.ts`). `null`
   * means SteamCMD isn't installed. Wrapped in an object like `steam`.
   */
  steamCmd: { items: SteamCmdItem[] } | null;
  releaseTag: string | null;
  /** The releases of `repo` (`owner/name`) a stand-in for GitHub serves; else GitHub is unreachable. */
  githubApi: { repo: string; releases: GithubRelease[] } | null;
  /** Whether todds is installed, as a stand-in that records what it is run with (see `todds.ts`). */
  todds: boolean;
  /** Whether a stand-in PrivateBin server takes the uploaded logs; else uploads reach no server. */
  privateBin: boolean;
  /** Files to write under the sandbox root before the app starts, by relative path. */
  seedFiles: Record<string, string>;
  /** Whether a second instance may run; false lets a test check that it is refused. */
  allowMultipleInstances: boolean;
};

export const test = base.extend<{ app: App } & Options>({
  appSettings: [null, { option: true }],
  communityRules: [null, { option: true }],
  dialogFile: [null, { option: true }],
  steam: [null, { option: true }],
  steamHelperReport: [NO_STEAM_REPORT, { option: true }],
  runningGames: [null, { option: true }],
  catalog: [null, { option: true }],
  replacements: [null, { option: true }],
  noVersionWarning: [null, { option: true }],
  rentry: [null, { option: true }],
  collections: [[], { option: true }],
  steamCmd: [null, { option: true }],
  releaseTag: [null, { option: true }],
  githubApi: [null, { option: true }],
  todds: [false, { option: true }],
  privateBin: [false, { option: true }],
  seedFiles: [{}, { option: true }],
  allowMultipleInstances: [true, { option: true }],
  app: async (
    {
      playwright,
      appSettings,
      communityRules,
      dialogFile,
      steam,
      steamHelperReport,
      runningGames,
      catalog,
      replacements,
      noVersionWarning,
      rentry,
      collections,
      steamCmd,
      releaseTag,
      githubApi: githubSetup,
      todds,
      privateBin,
      seedFiles,
      allowMultipleInstances,
    },
    use,
  ) => {
    const sandbox = await createSandbox(communityRules, appSettings);
    const steamApi =
      steam || collections.length ? await startSteamApi(steam?.items ?? [], collections) : null;
    const steamHelper = await writeSteamHelper(sandbox, steamHelperReport);
    const steamApiUrl = steamApi?.url ?? UNREACHABLE_STEAM_URL;
    const catalogServer = catalog ? await startCatalogServer(catalog) : null;
    const catalogUrl = catalogServer?.url ?? UNREACHABLE_CATALOG_URL;
    const replacementsServer = replacements
      ? await startReplacementsServer(replacements.rules)
      : null;
    const replacementsUrl = replacementsServer?.url ?? UNREACHABLE_REPLACEMENTS_URL;
    const noVersionWarningServer = noVersionWarning
      ? await startNoVersionWarningServer(noVersionWarning.ids)
      : null;
    const noVersionWarningUrl = noVersionWarningServer?.url ?? UNREACHABLE_NO_VERSION_WARNING_URL;
    const rentryServer = rentry !== null ? await startRentryServer(rentry) : null;
    const rentryUrl = rentryServer?.url ?? UNREACHABLE_RENTRY_URL;
    const steamCmdProgram = steamCmd ? await writeSteamCmd(sandbox, steamCmd.items) : "";
    const releasesServer = releaseTag ? await startReleasesServer(releaseTag) : null;
    const githubApi = githubSetup
      ? await startGithubApi(sandbox.root, githubSetup.repo, githubSetup.releases)
      : null;
    await writeFiles(sandbox, seedFiles);
    const toddsProgram = todds ? await writeTodds(sandbox) : "";
    const privateBinServer = privateBin ? await startPrivateBinServer() : null;
    const launchApp = (port: number) =>
      launch(
        sandbox,
        port,
        dialogFile,
        steamApiUrl,
        steamHelper,
        runningGames,
        catalogUrl,
        replacementsUrl,
        noVersionWarningUrl,
        rentryUrl,
        steamCmdProgram,
        releasesServer?.url ?? "http://127.0.0.1:1/releases/latest",
        toddsProgram,
        privateBinServer?.url ?? UNREACHABLE_PRIVATEBIN_URL,
        githubApi?.url ?? UNREACHABLE_GITHUB_URL,
        allowMultipleInstances,
      );
    const child = launchApp(nextPort);
    const { browser, page } = await connect(playwright.chromium, nextPort++);
    const startsOnGames =
      typeof appSettings === "object" &&
      appSettings !== null &&
      "start_on_games_screen" in appSettings &&
      appSettings.start_on_games_screen === true;
    await expect(
      startsOnGames
        ? page.getByRole("heading", { name: "Games", exact: true })
        : page.getByTestId("active-list"),
    ).toBeVisible();

    const pid = child.pid ?? 0;
    await use({
      page,
      sandbox,
      steamApi,
      catalogServer,
      replacementsServer,
      noVersionWarningServer,
      rentryServer,
      releasesServer,
      githubApi,
      privateBinServer,
      process: child,
      requestClose: () => postClose(pid),
      launchAnother: () => launchApp(nextPort++),
    });

    await browser.close().catch(() => undefined);
    child.kill();
    await steamApi?.close();
    await catalogServer?.close();
    await replacementsServer?.close();
    await noVersionWarningServer?.close();
    await rentryServer?.close();
    await releasesServer?.close();
    await githubApi?.close();
    await privateBinServer?.close();
    await removeSandbox(sandbox);
  },
});

export { expect };
