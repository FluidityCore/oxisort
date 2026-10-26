import { expect, test, type App } from "./app";
import { steamHelperArgs } from "./steam-helper";
import { menuItem } from "./ui";

const ITEM = "1000000005";
const COLLECTION = "9100";
const CHILDREN = ["1000000006", "1000000007"];

test.use({ collections: [{ id: COLLECTION, children: CHILDREN }] });

/**
 * What the Workshop browser window does when the user presses Subscribe. The
 * test sends the same event from the main window instead of driving the real
 * steamcommunity.com page.
 */
async function pressSubscribe(app: App, itemId: string) {
  await app.page.evaluate(
    (id) =>
      (
        window as unknown as {
          __TAURI_INTERNALS__: { invoke: (command: string, args: object) => Promise<unknown> };
        }
      ).__TAURI_INTERNALS__.invoke("plugin:event|emit", {
        event: "workshop-subscribe",
        payload: { game_id: "rimworld", item_id: id },
      }),
    itemId,
  );
}

test("has a menu item to browse the Workshop", async ({ app }) => {
  await expect(await menuItem(app.page, "Workshop", "Browse Workshop")).toBeVisible();
});

test.describe("when Steam subscribes", () => {
  test.use({ steamHelperReport: { status: "done", subscribed: [ITEM], failed: [] } });

  test("subscribes to an item at once and offers to rescan", async ({ app }) => {
    await pressSubscribe(app, ITEM);
    await expect(
      app.page.getByText("Subscribed to 1 mods. Steam is downloading them."),
    ).toBeVisible();
    await expect(app.page.getByRole("button", { name: "Rescan" }).last()).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual(["--steam-subscribe", "294100", ITEM]);
  });
});

test.describe("when the page is a collection", () => {
  test.use({ steamHelperReport: { status: "done", subscribed: CHILDREN, failed: [] } });

  test("asks, then subscribes to every item of the collection", async ({ app }) => {
    await pressSubscribe(app, COLLECTION);
    await expect(app.page.getByText("Subscribe to 2 mods?")).toBeVisible();
    await app.page.getByRole("button", { name: "Cancel" }).click();
    await expect(app.page.getByText("Subscribe to 2 mods?")).toHaveCount(0);

    await pressSubscribe(app, COLLECTION);
    await app.page
      .getByRole("alertdialog")
      .getByRole("button", { name: "Subscribe", exact: true })
      .click();
    await expect(
      app.page.getByText("Subscribed to 2 mods. Steam is downloading them."),
    ).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-subscribe",
      "294100",
      ...CHILDREN,
    ]);
  });
});

test.describe("when Steam isn't running", () => {
  test.use({ steamHelperReport: { status: "steam_not_running", message: "no client" } });

  test("shows an error", async ({ app }) => {
    await pressSubscribe(app, ITEM);
    await expect(app.page.getByText(/Steam isn't running/)).toBeVisible();
  });
});

test.describe("when Steam refuses an item", () => {
  test.use({
    steamHelperReport: {
      status: "done",
      subscribed: [],
      failed: [{ id: ITEM, reason: "Access denied" }],
    },
  });

  test("shows which item failed and why", async ({ app }) => {
    await pressSubscribe(app, ITEM);
    await expect(app.page.getByText(`Couldn't subscribe to ${ITEM}: Access denied`)).toBeVisible();
  });
});
