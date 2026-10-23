import { expect, test } from "./app";
import { issuesToggle, modRow } from "./ui";

test("a mod installed twice shows every copy and which one is used", async ({ app }) => {
  await modRow(app.page, "active", "test.mod.a").click();
  const details = app.page.locator("aside");

  await expect(details).toContainText("Installed 2 times");
  await expect(details).toContainText(/used\s*\S*Mods\\test-mod-a/);
  await expect(details).toContainText(/workshop\s*\S*294100\\1000000002/);
});

test("folders the scan couldn't read are listed with their reason", async ({ app }) => {
  await expect(issuesToggle(app.page)).toContainText("3 unreadable");
  await issuesToggle(app.page).click();

  const panel = app.page.getByText("Unreadable mods (3)").locator("..");
  await expect(panel).toContainText(/broken-xml.*invalid XML/s);
  await expect(panel).toContainText(/no-about.*missing About\/About\.xml/s);
  await expect(panel).toContainText(/no-package-id.*missing <packageId>/s);
});
