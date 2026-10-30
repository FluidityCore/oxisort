import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import type { Catalog } from "./catalog-server";
import { missingDialog, openMissingDialog } from "./missing";
import { openedUrls } from "./sandbox";
import { button, chooseMenuItem, issuesToggle, settingsTab } from "./ui";

const steamPage = (id: string) => `https://steamcommunity.com/sharedfiles/filedetails/?id=${id}`;

const CATALOG: Catalog = {
  version: 1,
  database: {
    "4001": { name: "Gone Mod", steamName: "[1.6] Gone Mod", packageId: "Test.Mod.Gone" },
    "4002": { steamName: "Absent Mod (Workshop title)", packageId: "test.mod.absent" },
    "4003": { name: "Nameless dependency holder", dependencies: { "4001": ["Gone Mod", ""] } },
    "4004": { tags: [{ tag: "Translation" }] },
  },
};

test.use({ catalog: CATALOG });

async function openSettings(app: App) {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Sorting");
  const dialog = app.page.getByRole("dialog", { name: "Settings" });
  await expect(dialog).toBeVisible();
  return dialog;
}

async function downloadCatalog(app: App) {
  const dialog = await openSettings(app);
  await expect(dialog.getByTestId("catalog-status")).toContainText("Not downloaded yet.");
  await dialog.getByRole("button", { name: "Download Workshop database" }).click();
  await expect(app.page.getByText("Workshop database updated: 3 mods")).toBeVisible();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

test("the Settings dialog downloads the Workshop database and shows its age and size", async ({
  app,
}) => {
  const dialog = await openSettings(app);
  await expect(dialog.getByTestId("catalog-status")).toContainText("Not downloaded yet.");

  await dialog.getByRole("button", { name: "Download Workshop database" }).click();
  await expect(dialog.getByTestId("catalog-status")).toContainText("3 mods · updated");
  await expect(dialog.getByRole("button", { name: "Update Workshop database" })).toBeEnabled();
  expect(app.catalogServer?.downloads()).toBe(1);

  const cached = join(app.sandbox.configDir, "rimworld", "catalog.json");
  expect(JSON.parse(await readFile(cached, "utf8"))).toEqual(CATALOG);
});

test("a missing mod shows its catalog name and opens its Workshop page", async ({ app }) => {
  await downloadCatalog(app);
  await openMissingDialog(app);
  const dialog = missingDialog(app);

  await expect(dialog.getByText("Gone Mod", { exact: true })).toBeVisible();
  await expect(dialog.getByText("test.mod.gone", { exact: true })).toBeVisible();
  await expect(dialog.getByText("Absent Mod (Workshop title)")).toBeVisible();
  await dialog.getByRole("button", { name: "Open Gone Mod on the Workshop" }).click();
  await dialog
    .getByRole("button", { name: "Open Absent Mod (Workshop title) on the Workshop" })
    .click();
  await expect.poll(() => openedUrls(app.sandbox)).toEqual([steamPage("4001"), steamPage("4002")]);
});

test("the issues name the missing dependency the catalog knows", async ({ app }) => {
  await downloadCatalog(app);
  await openMissingDialog(app);
  await app.page.keyboard.press("Escape");

  await issuesToggle(app.page).click();
  await expect(
    app.page.getByText("Requires Absent Mod (Workshop title) (not installed)"),
  ).toBeVisible();
});

test("names appear in an open list once the database is downloaded", async ({ app }) => {
  await openMissingDialog(app);
  await expect(missingDialog(app).getByText("test.mod.gone", { exact: true })).toBeVisible();
  await expect(missingDialog(app).getByText("Gone Mod", { exact: true })).toHaveCount(0);
  await expect(missingDialog(app).getByRole("button", { name: /on the Workshop/ })).toHaveCount(0);
  await app.page.keyboard.press("Escape");

  await downloadCatalog(app);
  await button(app.page, "2 missing").click();
  await expect(missingDialog(app).getByText("Gone Mod", { exact: true })).toBeVisible();
});

test("a database downloaded earlier is used without downloading again", async ({ app }) => {
  const folder = join(app.sandbox.configDir, "rimworld");
  await mkdir(folder, { recursive: true });
  await writeFile(join(folder, "catalog.json"), JSON.stringify(CATALOG), "utf8");

  await openMissingDialog(app);
  await expect(missingDialog(app).getByText("Gone Mod", { exact: true })).toBeVisible();
  expect(app.catalogServer?.downloads()).toBe(0);
});
