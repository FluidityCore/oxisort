import { defineConfig } from "@playwright/test";

// Each test launches its own Oxisort window and talks to its WebView2 over
// CDP, so tests run one at a time. Windows only: WebView2 is what exposes CDP.
export default defineConfig({
  testDir: ".",
  testMatch: "*.spec.ts",
  globalSetup: "./global-setup.ts",
  workers: 1,
  fullyParallel: false,
  timeout: 60_000,
  expect: { timeout: 10_000 },
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  use: { trace: "retain-on-failure" },
});
