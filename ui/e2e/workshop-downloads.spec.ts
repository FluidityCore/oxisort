import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { steamHelperArgs } from "./steam-helper";
import { steamCmdScript } from "./steamcmd";
import { chooseMenuItem } from "./ui";

const INSTALLED = "1000000001";
const ITEM = "1000000005";
const COLLECTION = "9100";
const FRESH = ["1000000006", "1000000007"];
const UPDATED = 1_700_000_000;

test.use({
  steam: {
    items: [
      { id: ITEM, title: "Lone Item", time_updated: UPDATED },
      { id: FRESH[0], title: "Fresh Six", time_updated: UPDATED },
      { id: FRESH[1], title: "Fresh Seven", time_updated: UPDATED },
    ],
  },
  collections: [{ id: COLLECTION, children: [INSTALLED, ...FRESH] }],
});

/**
 * What the Workshop browser window does when the user presses an Add button.
 * The test sends the same event from the main window instead of driving the
 * real steamcommunity.com page.
 */
async function pressAdd(app: App, itemId: string, onlyMissing: boolean) {
  await app.page.evaluate(
    ({ id, missing }) =>
      (
        window as unknown as {
          __TAURI_INTERNALS__: { invoke: (command: string, args: object) => Promise<unknown> };
        }
      ).__TAURI_INTERNALS__.invoke("plugin:event|emit", {
        event: "workshop-add",
        payload: { game_id: "rimworld", item_id: id, only_missing: missing },
      }),
    { id: itemId, missing: onlyMissing },
  );
}

function listDialog(app: App) {
  return app.page.getByRole("dialog", { name: "Workshop download list" });
}

function listFile(app: App): string {
  return join(app.sandbox.configDir, "rimworld", "workshop-downloads.json");
}

async function openList(app: App) {
  await chooseMenuItem(app.page, "Workshop", /Download list/);
  await expect(listDialog(app)).toBeVisible();
}

function listedIds(app: App): Promise<string[]> {
  return listDialog(app)
    .getByTestId("download-item")
    .evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.itemId ?? ""));
}

/** The ids of the list as saved on disk, which is what the next run reads. */
async function savedIds(app: App): Promise<string[]> {
  const saved = JSON.parse(await readFile(listFile(app), "utf8")) as { items: { id: string }[] };
  return saved.items.map((item) => item.id);
}

test.describe("adding from the Workshop browser", () => {
  test("an item is listed with its Steam title and saved for the next run", async ({ app }) => {
    await pressAdd(app, ITEM, false);
    await expect(app.page.getByText("Added 1 item to the download list")).toBeVisible();

    await openList(app);
    await expect(listDialog(app).getByTestId("download-item")).toHaveText(/Lone Item/);
    const saved = JSON.parse(await readFile(listFile(app), "utf8"));
    expect(saved).toEqual({ items: [{ id: ITEM, name: "Lone Item" }] });
  });

  test("a collection adds all its items, or only the ones that are not installed", async ({
    app,
  }) => {
    await pressAdd(app, COLLECTION, true);
    await expect(app.page.getByText("Added 2 items to the download list")).toBeVisible();
    await openList(app);
    await expect.poll(() => listedIds(app)).toEqual(FRESH);

    // The installed item is only added when asked for; the others are listed already.
    await app.page.keyboard.press("Escape");
    await pressAdd(app, COLLECTION, false);
    await expect(app.page.getByText("Added 1 item to the download list")).toBeVisible();
    await openList(app);
    await expect.poll(() => listedIds(app)).toEqual([...FRESH, INSTALLED]);
    const installed = listDialog(app)
      .getByTestId("download-item")
      .and(app.page.locator(`[data-item-id="${INSTALLED}"]`));
    await expect(installed).toContainText("Installed");
  });

  test("an item that is listed already is not added twice", async ({ app }) => {
    await pressAdd(app, ITEM, false);
    await expect(app.page.getByText("Added 1 item to the download list")).toBeVisible();
    await pressAdd(app, ITEM, false);
    await expect(app.page.getByText(/Nothing new to add: 1 already on the list/)).toBeVisible();
    await openList(app);
    await expect.poll(() => listedIds(app)).toEqual([ITEM]);
  });
});

test.describe("the list dialog", () => {
  test("adds by id or Workshop URL, and takes items off or clears the list", async ({ app }) => {
    await openList(app);
    await expect(listDialog(app).getByText(/The list is empty/)).toBeVisible();
    const input = listDialog(app).getByRole("textbox", { name: "Item id or URL" });
    const add = listDialog(app).getByRole("button", { name: "Add", exact: true });

    await input.fill(ITEM);
    await add.click();
    await expect(listDialog(app).getByTestId("download-item")).toHaveText(/Lone Item/);
    await expect(input).toHaveValue("");

    await input.fill(`https://steamcommunity.com/sharedfiles/filedetails/?id=${COLLECTION}`);
    await listDialog(app).getByRole("checkbox", { name: "Only missing" }).click();
    await add.click();
    await expect.poll(() => listedIds(app)).toEqual([ITEM, ...FRESH]);

    await listDialog(app).getByRole("button", { name: "Remove Lone Item" }).click();
    await expect.poll(() => listedIds(app)).toEqual(FRESH);
    expect(await savedIds(app)).toEqual(FRESH);

    await listDialog(app).getByRole("button", { name: "Clear list" }).click();
    await expect.poll(() => listedIds(app)).toEqual([]);
    expect(await savedIds(app)).toEqual([]);
  });

  test("refuses text that is not an id or a Workshop URL", async ({ app }) => {
    await openList(app);
    await listDialog(app).getByRole("textbox", { name: "Item id or URL" }).fill("not an id");
    await listDialog(app).getByRole("button", { name: "Add", exact: true }).click();
    await expect(app.page.getByText(/Invalid Workshop collection URL/)).toBeVisible();
    expect(await listedIds(app)).toEqual([]);
    await expect(stat(listFile(app))).rejects.toThrow();
  });
});

test.describe("downloading the list with Steam", () => {
  test.use({ steamHelperReport: { status: "done", subscribed: [ITEM, ...FRESH], failed: [] } });

  test("subscribes to every listed item and empties the list", async ({ app }) => {
    await pressAdd(app, ITEM, false);
    await pressAdd(app, COLLECTION, true);
    await openList(app);
    await expect.poll(() => listedIds(app)).toEqual([ITEM, ...FRESH]);

    await listDialog(app).getByRole("button", { name: "Download with Steam (3)" }).click();
    await expect(
      app.page.getByText("Subscribed to 3 mods. Steam is downloading them."),
    ).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-subscribe",
      "294100",
      ITEM,
      ...FRESH,
    ]);
    await expect.poll(() => listedIds(app)).toEqual([]);
    expect(await savedIds(app)).toEqual([]);
  });
});

test.describe("downloading the list with SteamCMD", () => {
  test.use({
    steamCmd: {
      items: [
        { id: ITEM, name: "Lone Item", packageId: "test.mod.lone" },
        { id: FRESH[0], name: "Fresh Six", packageId: "test.mod.six" },
        { id: FRESH[1], fails: "Access Denied" },
      ],
    },
  });

  test("downloads the listed items and keeps the ones that failed", async ({ app }) => {
    await pressAdd(app, ITEM, false);
    await pressAdd(app, COLLECTION, true);
    await openList(app);
    await expect.poll(() => listedIds(app)).toEqual([ITEM, ...FRESH]);

    await listDialog(app).getByRole("button", { name: "Download with SteamCMD (3)" }).click();
    const progress = app.page.getByRole("dialog", { name: "Download with SteamCMD" });
    const state = (id: string) =>
      progress.getByTestId("steamcmd-item").and(app.page.locator(`[data-item-id="${id}"]`));
    await expect(state(ITEM)).toHaveAttribute("data-state", "Downloaded");
    await expect(state(FRESH[0])).toHaveAttribute("data-state", "Downloaded");
    await expect(state(FRESH[1])).toHaveAttribute("data-state", "Failed");

    const script = await steamCmdScript(app.sandbox);
    expect(script.slice(1)).toEqual([
      "login anonymous",
      `workshop_download_item 294100 ${ITEM}`,
      `workshop_download_item 294100 ${FRESH[0]}`,
      `workshop_download_item 294100 ${FRESH[1]}`,
      "quit",
    ]);
    await progress.getByRole("button", { name: "Done" }).click();

    // The downloaded items leave the list; the failed one stays to try again.
    await openList(app);
    await expect.poll(() => listedIds(app)).toEqual([FRESH[1]]);
    expect(await savedIds(app)).toEqual([FRESH[1]]);
  });
});
