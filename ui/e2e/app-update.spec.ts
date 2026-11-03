import { expect, test } from "./app";
import { chooseMenuItem, settingsDialog, settingsTab } from "./ui";

test.describe("a newer app release", () => {
  test.use({ releaseTag: "v9.0.0" });

  test("shows a startup toast and opens the checked release", async ({ app }) => {
    await expect(app.page.getByText("Oxisort 9.0.0 is available")).toBeVisible();
    expect(app.releasesServer?.requests()).toBe(1);
    await app.page.getByRole("button", { name: "Open release" }).click();
    await expect
      .poll(async () => (await import("node:fs/promises")).readFile(app.sandbox.openUrlLog, "utf8"))
      .toContain("/releases/tag/v9.0.0");
  });
});

test.describe("same app version", () => {
  test.use({ releaseTag: "v0.1.0" });

  test("manual check says the app is up to date", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Application");
    await settingsDialog(app.page).getByRole("button", { name: "Check for updates" }).click();
    await expect(app.page.getByText("Oxisort is up to date")).toBeVisible();
  });

  test("the Help menu checks too", async ({ app }) => {
    await chooseMenuItem(app.page, "Help", "Check for Oxisort updates");
    await expect(app.page.getByText("Oxisort is up to date")).toBeVisible();
  });
});

test.describe("startup checking disabled", () => {
  test.use({ appSettings: { check_updates_on_start: false }, releaseTag: "v9.0.0" });

  test("does not request releases on startup", async ({ app }) => {
    expect(app.releasesServer?.requests()).toBe(0);
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Application");
    await expect(
      app.page.getByRole("checkbox", { name: "Check for updates on start" }),
    ).not.toBeChecked();
  });
});
