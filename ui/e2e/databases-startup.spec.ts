import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import type { Catalog } from "./catalog-server";

const CATALOG: Catalog = {
  version: 1,
  database: { "4001": { name: "Gone Mod", packageId: "test.mod.gone" } },
};

test.use({
  catalog: CATALOG,
  replacements: { rules: [] },
  noVersionWarning: { ids: ["some.mod"] },
});

function cached(app: App, file: string): string {
  return join(app.sandbox.configDir, "rimworld", file);
}

async function exists(path: string): Promise<boolean> {
  return stat(path).then(
    () => true,
    () => false,
  );
}

test.describe("with update on startup on", () => {
  test.use({ appSettings: { update_databases_on_start: true } });

  test("the databases are downloaded in the background without blocking the list", async ({
    app,
  }) => {
    await expect(app.page.getByTestId("active-list")).toBeVisible();
    await expect.poll(() => exists(cached(app, "catalog.json"))).toBe(true);
    await expect.poll(() => exists(cached(app, "replacements.json.gz"))).toBe(true);
    await expect.poll(() => exists(cached(app, "no_version_warning.xml"))).toBe(true);
    expect(app.catalogServer?.downloads()).toBe(1);
    expect(app.replacementsServer?.downloads()).toBe(1);
    expect(app.noVersionWarningServer?.downloads()).toBe(1);
    expect(JSON.parse(await readFile(cached(app, "catalog.json"), "utf8")).version).toBe(1);
  });

  test("a database that can't be updated shows a toast and the others still update", async ({
    app,
  }) => {
    // The community rules point at an address where nothing listens.
    await expect(app.page.getByText(/Community rules couldn't be updated/)).toBeVisible();
    await expect.poll(() => exists(cached(app, "catalog.json"))).toBe(true);
    expect(await exists(cached(app, "community-rules.json"))).toBe(false);
    await expect(app.page.getByTestId("active-list")).toBeVisible();
  });
});

test("without the option, nothing is downloaded when the app starts", async ({ app }) => {
  await expect(app.page.getByTestId("active-list")).toBeVisible();
  await expect(app.page.getByText(/couldn't be updated/)).toHaveCount(0);
  expect(app.catalogServer?.downloads()).toBe(0);
  expect(app.replacementsServer?.downloads()).toBe(0);
  expect(app.noVersionWarningServer?.downloads()).toBe(0);
  expect(await exists(cached(app, "catalog.json"))).toBe(false);
});
