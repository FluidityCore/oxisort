import { expect, test, type App } from "./app";
import { openedUrls } from "./sandbox";
import { button, chooseMenuItem, menuItem, modRow } from "./ui";

// test.mod.a is outdated; its replacement isn't installed. test.mod.workshop is
// outdated too, and its replacement (test.mod.oddcase) is installed.
test.use({
  replacements: {
    rules: [
      {
        oldPackageId: "Test.Mod.A",
        newPackageId: "Test.Mod.A.Continued",
        newName: "Test Mod A Continued",
        newWorkshopId: "5550001",
      },
      {
        oldPackageId: "Test.Mod.Workshop",
        newPackageId: "Test.Mod.OddCase",
        newName: "Odd Case",
        newWorkshopId: "",
      },
      {
        oldPackageId: "Not.Installed",
        newPackageId: "Other.Mod",
        newName: "Unrelated",
        newWorkshopId: "5550002",
      },
    ],
  },
});

async function downloadDatabase(app: App) {
  await chooseMenuItem(app.page, "Mods", /^Replacements/);
  const dialog = app.page.getByRole("dialog", { name: "Replacements" });
  await expect(dialog.getByTestId("replacements-status")).toHaveText(/not downloaded/);
  await dialog.getByRole("button", { name: "Download database" }).click();
  await expect(dialog.getByTestId("replacements-status")).toContainText("3 entries");
  return dialog;
}

test("before downloading, the details show no suggestion", async ({ app }) => {
  await modRow(app.page, "active", "test.mod.a").click();
  await expect(app.page.getByRole("region", { name: "Replacement" })).toHaveCount(0);
  expect(app.replacementsServer?.downloads()).toBe(0);
});

test("after updating, the panel lists the installed outdated mods", async ({ app }) => {
  const dialog = await downloadDatabase(app);
  const entries = dialog.getByTestId("replacement-entry");
  await expect(entries).toHaveCount(2);
  await expect(entries.filter({ hasText: "Test Mod A" })).toContainText(
    "Use Test Mod A Continued instead",
  );
  const installed = entries.filter({ hasText: "Odd Case" });
  await expect(installed.getByText("Installed")).toBeVisible();
  await expect(installed.getByRole("button", { name: "Open page" })).toHaveCount(0);
  await expect(dialog.getByText("Unrelated")).toHaveCount(0);
  expect(app.replacementsServer?.downloads()).toBe(1);
});

test("the details suggest the replacement and open its page", async ({ app }) => {
  const dialog = await downloadDatabase(app);
  await dialog.getByRole("button", { name: "Close" }).click();
  await modRow(app.page, "active", "test.mod.a").click();
  const note = app.page.getByRole("region", { name: "Replacement" });
  await expect(note).toContainText("Use Test Mod A Continued instead");
  await note.getByRole("button", { name: "Open page" }).click();
  await expect
    .poll(() => openedUrls(app.sandbox))
    .toEqual(["https://steamcommunity.com/sharedfiles/filedetails/?id=5550001"]);
});

test("a mod without a replacement has no suggestion", async ({ app }) => {
  const dialog = await downloadDatabase(app);
  await dialog.getByRole("button", { name: "Close" }).click();
  await modRow(app.page, "active", "ludeon.rimworld").click();
  await expect(app.page.getByRole("region", { name: "Replacement" })).toHaveCount(0);
});

test("the downloaded database is still there after a rescan", async ({ app }) => {
  const dialog = await downloadDatabase(app);
  await dialog.getByRole("button", { name: "Close" }).click();
  await button(app.page, "Rescan").click();
  await expect(await menuItem(app.page, "Mods", "Replacements (2)")).toBeVisible();
});
