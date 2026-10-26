import { expect, test, type App } from "./app";
import { steamHelperArgs } from "./steam-helper";
import { modRow } from "./ui";

const LOCAL = "test.mod.a";
const WORKSHOP = "test.mod.workshop";
const WORKSHOP_ITEM = "1000000001";

async function openMenu(app: App, id: string) {
  await modRow(app.page, "active", id).click({ button: "right" });
  await expect(app.page.getByRole("menu")).toBeVisible();
}

function menuItem(app: App, name: string | RegExp) {
  return app.page.getByRole("menuitem", { name });
}

async function unsubscribe(app: App, id: string) {
  await openMenu(app, id);
  await menuItem(app, /Unsubscribe/).click();
  await app.page.getByRole("button", { name: "Unsubscribe", exact: true }).click();
}

test("only workshop mods can be unsubscribed from, and only local ones deleted", async ({
  app,
}) => {
  await openMenu(app, LOCAL);
  await expect(menuItem(app, /^Delete…$/)).toBeVisible();
  await expect(menuItem(app, /Unsubscribe/)).toHaveCount(0);
  await app.page.keyboard.press("Escape");

  await openMenu(app, WORKSHOP);
  await expect(menuItem(app, /Unsubscribe/)).toBeVisible();
  await expect(menuItem(app, /^Delete…$/)).toHaveCount(0);
});

test.describe("when Steam unsubscribes", () => {
  test.use({ steamHelperReport: { status: "done", unsubscribed: [WORKSHOP_ITEM], failed: [] } });

  test("asks, then reports that Steam will remove the files", async ({ app }) => {
    await openMenu(app, WORKSHOP);
    await menuItem(app, /Unsubscribe/).click();
    await expect(app.page.getByText("Unsubscribe from this mod?")).toBeVisible();
    await expect(app.page.getByTestId("unsubscribe-list")).toContainText("Test Workshop Mod");
    await app.page.getByRole("button", { name: "Cancel" }).click();
    await expect(app.page.getByTestId("unsubscribe-list")).toHaveCount(0);

    await unsubscribe(app, WORKSHOP);
    await expect(app.page.getByText("Steam will remove them shortly")).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-unsubscribe",
      "294100",
      WORKSHOP_ITEM,
    ]);
  });
});

test.describe("when Steam isn't running", () => {
  test.use({ steamHelperReport: { status: "steam_not_running", message: "no client" } });

  test("shows an error", async ({ app }) => {
    await unsubscribe(app, WORKSHOP);
    await expect(app.page.getByText(/Steam isn't running/)).toBeVisible();
  });
});

test.describe("when Steam refuses an item", () => {
  test.use({
    steamHelperReport: {
      status: "done",
      unsubscribed: [],
      failed: [{ id: WORKSHOP_ITEM, reason: "Access denied" }],
    },
  });

  test("shows which mod failed and why", async ({ app }) => {
    await unsubscribe(app, WORKSHOP);
    await expect(
      app.page.getByText(`Couldn't unsubscribe from ${WORKSHOP}: Access denied`),
    ).toBeVisible();
  });
});
