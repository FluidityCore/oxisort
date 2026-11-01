import { expect, test, type App } from "./app";
import { addMod } from "./sandbox";
import { chooseMenuItem, modRow, settingsDialog, settingsTab } from "./ui";

const NEW_MOD = "test.mod.watched";

async function copyNewMod(app: App) {
  await addMod(app.sandbox, "WatchedMod", { name: "Watched Mod", packageId: NEW_MOD });
}

function toast(app: App) {
  return app.page.locator("[data-sonner-toast]", { hasText: "The mod folders changed." });
}

test.describe("watching turned on", () => {
  test.use({ appSettings: { watch_mod_folders: true } });

  test("a mod folder copied in appears without rescanning", async ({ app }) => {
    await expect(modRow(app.page, "active", "test.mod.a")).toBeVisible();
    await copyNewMod(app);
    await expect(modRow(app.page, "inactive", NEW_MOD)).toBeVisible();
  });

  test("unsaved changes are kept and a toast offers to rescan", async ({ app }) => {
    await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
    await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();

    await copyNewMod(app);
    await expect(toast(app)).toBeVisible();
    await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();
    await expect(modRow(app.page, "inactive", NEW_MOD)).toHaveCount(0);

    await toast(app).getByRole("button", { name: "Rescan" }).click();
    await app.page
      .getByRole("alertdialog", { name: "Discard unsaved changes?" })
      .getByRole("button", { name: "Discard changes" })
      .click();
    await expect(modRow(app.page, "inactive", NEW_MOD)).toBeVisible();
  });
});

test("watching is off by default and turned on in Settings", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Application");
  const dialog = settingsDialog(app.page);
  const checkbox = dialog.getByRole("checkbox", {
    name: "Scan again when the mod folders change",
  });
  await expect(checkbox).not.toBeChecked();
  await checkbox.click();
  await expect(checkbox).toBeChecked();
  await app.page.keyboard.press("Escape");

  await copyNewMod(app);
  await expect(modRow(app.page, "inactive", NEW_MOD)).toBeVisible();
});
