import { defineConfig } from "@playwright/test";

// Pure-logic tests that run without launching the app: `bun run test`.
export default defineConfig({
  testDir: "../src",
  testMatch: "**/*.test.ts",
  reporter: "list",
});
