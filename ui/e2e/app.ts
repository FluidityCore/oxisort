import { spawn, type ChildProcess, execFileSync } from "node:child_process";
import { join } from "node:path";

import { test as base, expect, type Browser, type BrowserType, type Page } from "@playwright/test";

import { APP_EXE, REPO_ROOT } from "./paths";
import { createSandbox, removeSandbox, type Sandbox } from "./sandbox";

export type App = {
  page: Page;
  sandbox: Sandbox;
  process: ChildProcess;
  /** Asks the window to close, like clicking its native close button. */
  requestClose: () => void;
};

// A fresh port per launch avoids reconnecting to a WebView2 that is still exiting.
let nextPort = 9400 + Math.floor(Math.random() * 400);

function launch(sandbox: Sandbox, port: number, dialogFile: string | null): ChildProcess {
  return spawn(APP_EXE, [], {
    // Debug builds export TypeScript bindings relative to `src-tauri`.
    cwd: join(REPO_ROOT, "src-tauri"),
    env: {
      ...process.env,
      OXISORT_CONFIG_DIR: sandbox.configDir,
      OXISORT_HOME: sandbox.homeDir,
      OXISORT_DIALOG_PATH: dialogFile ? join(sandbox.root, dialogFile) : "",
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
  /** Cached community rules database, set with `test.use`. */
  communityRules: unknown;
  /** File in the sandbox that open and save dialogs answer with, skipping them. */
  dialogFile: string | null;
};

export const test = base.extend<{ app: App } & Options>({
  communityRules: [null, { option: true }],
  dialogFile: [null, { option: true }],
  app: async ({ playwright, communityRules, dialogFile }, use) => {
    const sandbox = await createSandbox(communityRules);
    const child = launch(sandbox, nextPort, dialogFile);
    const { browser, page } = await connect(playwright.chromium, nextPort++);
    await expect(page.getByTestId("active-list")).toBeVisible();

    const pid = child.pid ?? 0;
    await use({ page, sandbox, process: child, requestClose: () => postClose(pid) });

    await browser.close().catch(() => undefined);
    child.kill();
    await removeSandbox(sandbox);
  },
});

export { expect };
