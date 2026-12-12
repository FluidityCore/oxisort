import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { startCatalogServer, type Catalog } from "./catalog-server";
import { readSettings } from "./sandbox";
import { chooseMenuItem, chooseOption, settingsDialog, settingsTab } from "./ui";

const DEFAULT_CATALOG: Catalog = {
  version: 1,
  database: { "4001": { name: "Default Mod", packageId: "test.mod.default" } },
};

const CUSTOM_CATALOG: Catalog = {
  version: 1,
  database: {
    "5001": { name: "Custom One", packageId: "test.mod.custom1" },
    "5002": { name: "Custom Two", packageId: "test.mod.custom2" },
  },
};

const DATABASES = ["Community rules", "Steam DB", "Use This Instead", "No Version Warning"];

const KIND_LABELS = { default: "Default source", url: "Custom URL", file: "Local file" };

test.use({ catalog: DEFAULT_CATALOG });

async function openSettings(app: App) {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Databases");
  return settingsDialog(app.page);
}

async function saveSource(app: App, database: string, kind: "url" | "file", value: string) {
  const dialog = await openSettings(app);
  await chooseOption(
    dialog.getByRole("combobox", { name: `${database} source` }),
    KIND_LABELS[kind],
  );
  await dialog
    .getByRole("textbox", { name: `${database} ${kind === "url" ? "URL" : "file"}` })
    .fill(value);
  await dialog.getByRole("button", { name: `Save ${database} source` }).click();
  await expect(app.page.getByText(`${database} source saved`)).toBeVisible();
  return dialog;
}

test("Settings shows the source of every database, the game's own by default", async ({ app }) => {
  const dialog = await openSettings(app);
  for (const database of DATABASES) {
    await expect(dialog.getByRole("combobox", { name: `${database} source` })).toHaveText(
      KIND_LABELS.default,
    );
  }
  await expect(dialog.getByRole("textbox", { name: /URL|file$/ })).toHaveCount(0);
});

test("the Steam DB is downloaded from a custom URL instead of the default one", async ({ app }) => {
  const custom = await startCatalogServer(CUSTOM_CATALOG);
  try {
    const dialog = await saveSource(app, "Steam DB", "url", custom.url);
    await dialog.getByRole("button", { name: "Download Workshop database" }).click();
    await expect(dialog.getByTestId("catalog-status")).toContainText("2 mods");
    expect(custom.downloads()).toBe(1);
    expect(app.catalogServer?.downloads()).toBe(0);
    expect((await readSettings(app.sandbox)).catalog_source).toEqual({
      kind: "url",
      value: custom.url,
    });
  } finally {
    await custom.close();
  }
});

test("a local file is the source of the No Version Warning list", async ({ app }) => {
  const path = join(app.sandbox.root, "ModIdsToFix.xml");
  await writeFile(path, "<ModIdsToFix><li>a.mod</li><li>b.mod</li><li>c.mod</li></ModIdsToFix>");
  const dialog = await saveSource(app, "No Version Warning", "file", path);
  await dialog.getByRole("button", { name: "Download No Version Warning list" }).click();
  await expect(dialog.getByTestId("no-version-warning-status")).toContainText("3 mods");
  expect(app.noVersionWarningServer?.downloads() ?? 0).toBe(0);
});

for (const database of ["Steam DB", "Use This Instead", "No Version Warning"]) {
  test(`an invalid ${database} URL is refused with a clear error and not saved`, async ({
    app,
  }) => {
    const dialog = await openSettings(app);
    await chooseOption(
      dialog.getByRole("combobox", { name: `${database} source` }),
      KIND_LABELS.url,
    );
    await dialog.getByRole("textbox", { name: `${database} URL` }).fill("ftp://example.com/db");
    await dialog.getByRole("button", { name: `Save ${database} source` }).click();
    await expect(
      dialog.getByText(`${database} URL must be a valid http:// or https:// URL`),
    ).toBeVisible();
    const saved = await readSettings(app.sandbox);
    expect(JSON.stringify(saved)).not.toContain("ftp://");
  });
}

test("a missing local file is refused naming the database and the path", async ({ app }) => {
  const dialog = await openSettings(app);
  await chooseOption(
    dialog.getByRole("combobox", { name: "Use This Instead source" }),
    KIND_LABELS.file,
  );
  await dialog
    .getByRole("textbox", { name: "Use This Instead file" })
    .fill(join(app.sandbox.root, "nowhere.json.gz"));
  await dialog.getByRole("button", { name: "Save Use This Instead source" }).click();
  await expect(dialog.getByText(/Use This Instead file .*nowhere\.json\.gz/)).toBeVisible();
});

test("settings saved with only a community rules source still load", async ({ app }) => {
  const settings = await readSettings(app.sandbox);
  const old = {
    game_dir: settings.game_dir,
    community_rules_source: { kind: "url", value: "http://x.test/r.json" },
  };
  await writeFile(join(app.sandbox.configDir, "rimworld", "settings.json"), JSON.stringify(old));
  const dialog = await openSettings(app);
  await expect(dialog.getByRole("combobox", { name: "Community rules source" })).toHaveText(
    KIND_LABELS.url,
  );
  await expect(dialog.getByRole("textbox", { name: "Community rules URL" })).toHaveValue(
    "http://x.test/r.json",
  );
  await expect(dialog.getByRole("combobox", { name: "Steam DB source" })).toHaveText(
    KIND_LABELS.default,
  );
});

const NO_DATABASES = "This game has no databases to download.";

test("a game without databases of its own says so instead of listing them", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Databases", "Project Zomboid");
  const dialog = settingsDialog(app.page);
  await expect(dialog.getByText(NO_DATABASES)).toBeVisible();
  await expect(dialog.getByRole("combobox", { name: / source$/ })).toHaveCount(0);
  await expect(dialog.getByTestId("catalog-status")).toHaveCount(0);
  await expect(dialog.getByTestId("no-version-warning-status")).toHaveCount(0);
});

test.describe("with a Steam DB source saved for Project Zomboid", () => {
  const url = "http://x.test/db.json";
  test.use({
    seedFiles: {
      "oxisort/zomboid/settings.json": JSON.stringify({
        catalog_source: { kind: "url", value: url },
      }),
    },
  });

  test("that database is still listed, and only that one", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Databases", "Project Zomboid");
    const dialog = settingsDialog(app.page);
    await expect(dialog.getByRole("combobox", { name: / source$/ })).toHaveText([KIND_LABELS.url]);
    await expect(dialog.getByRole("textbox", { name: "Steam DB URL" })).toHaveValue(url);
    await expect(dialog.getByTestId("catalog-status")).toBeVisible();
    await expect(dialog.getByText(NO_DATABASES)).toHaveCount(0);
  });
});

test("the update on startup option is saved in the app settings", async ({ app }) => {
  await openSettings(app);
  await settingsTab(app.page, "Application");
  const dialog = settingsDialog(app.page);
  const option = dialog.getByRole("checkbox", { name: "Update the databases when Oxisort starts" });
  await expect(option).not.toBeChecked();
  await option.click();
  const appJson = join(app.sandbox.configDir, "app.json");
  await expect
    .poll(async () => JSON.parse(await readFile(appJson, "utf8")).update_databases_on_start)
    .toBe(true);
  await expect(option).toBeChecked();
});
