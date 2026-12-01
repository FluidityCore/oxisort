import { access, readFile } from "node:fs/promises";
import { join } from "node:path";

import type { Locator } from "@playwright/test";

import { expect, test, type App } from "./app";
import { openedUrls } from "./sandbox";
import { steamHelperArgs } from "./steam-helper";
import { button, chooseMenuItem, modRow } from "./ui";
import {
  CMD_ITEM,
  CMD_MOD_ID,
  CMD_MOD_NAME,
  STEAM_ITEM,
  STEAM_SIZE,
  STEAM_UPDATED,
  writeAcfFixtures,
} from "./workshop-acf";

const NOT_INSTALLED = "3333333333";
const ITEMS = 4;

/** Writes the fixtures, rescans so the SteamCMD mod is known, and opens the dialog. */
async function openDialog(app: App): Promise<Locator> {
  await writeAcfFixtures(app.sandbox);
  await button(app.page, "Rescan").click();
  await expect(modRow(app.page, "inactive", CMD_MOD_ID)).toBeVisible();
  await chooseMenuItem(app.page, "Workshop", "Workshop items…");
  const dialog = app.page.getByTestId("acf-view");
  await expect(dialog.getByTestId("acf-row")).toHaveCount(ITEMS);
  return dialog;
}

function itemRow(dialog: Locator, id: string): Locator {
  return dialog.locator(`[data-testid="acf-row"][data-workshop-id="${id}"]`);
}

/** The text of each cell of an item's row, by column. */
async function cellsOf(dialog: Locator, id: string): Promise<Record<string, string>> {
  const cells = itemRow(dialog, id).locator("td[data-column]");
  return cells.evaluateAll((tds) =>
    Object.fromEntries(
      tds.map((td) => [(td as HTMLElement).dataset.column ?? "", td.textContent ?? ""]),
    ),
  );
}

function filter(dialog: Locator, column: string): Locator {
  return dialog.getByTestId(`acf-filter-${column}`);
}

test("lists the items of both .acf files with their mod, dates, size and state", async ({
  app,
}) => {
  const dialog = await openDialog(app);
  const date = (seconds: number) => new Date(seconds * 1000).toLocaleString("en");
  expect(await cellsOf(dialog, STEAM_ITEM)).toEqual({
    id: STEAM_ITEM,
    mod: "Test Workshop Mod",
    source: "Steam",
    updated: date(STEAM_UPDATED),
    touched: date(1_700_000_100),
    size: `${(STEAM_SIZE / 1024 / 1024).toFixed(1)} MB`,
    active: "Yes",
  });
  expect(await cellsOf(dialog, CMD_ITEM)).toMatchObject({
    mod: CMD_MOD_NAME,
    source: "SteamCMD",
    size: "4.0 KB",
    active: "No",
  });
  expect(await cellsOf(dialog, NOT_INSTALLED)).toMatchObject({
    mod: "",
    touched: "",
    active: "No",
  });
  await expect(dialog.getByTestId("acf-count")).toHaveText(`${ITEMS} of ${ITEMS} items`);
});

test("each column has its own search", async ({ app }) => {
  const dialog = await openDialog(app);
  const rows = dialog.getByTestId("acf-row");
  await filter(dialog, "source").fill("steamcmd");
  await expect(rows).toHaveCount(2);
  await filter(dialog, "mod").fill("quoted");
  await expect(rows).toHaveCount(1);
  await expect(itemRow(dialog, CMD_ITEM)).toBeVisible();
  await expect(dialog.getByTestId("acf-count")).toHaveText(`1 of ${ITEMS} items`);

  await filter(dialog, "source").fill("");
  await filter(dialog, "mod").fill("");
  await filter(dialog, "active").fill("yes");
  await expect(rows).toHaveCount(1);
  await expect(itemRow(dialog, STEAM_ITEM)).toBeVisible();

  await filter(dialog, "id").fill("zzz");
  await expect(rows).toHaveCount(0);
  await expect(dialog.getByTestId("acf-empty")).toBeVisible();
});

test("opens the Workshop page of an item", async ({ app }) => {
  const dialog = await openDialog(app);
  await itemRow(dialog, NOT_INSTALLED)
    .getByRole("button", { name: /Open the Workshop page/ })
    .click();
  await expect
    .poll(() => openedUrls(app.sandbox))
    .toEqual([`https://steamcommunity.com/sharedfiles/filedetails/?id=${NOT_INSTALLED}`]);
});

test.describe("exporting", () => {
  test.use({ dialogFile: "items.csv" });

  test("writes the shown items as CSV, quoting what needs it", async ({ app }) => {
    const dialog = await openDialog(app);
    await filter(dialog, "source").fill("steamcmd");
    await expect(dialog.getByTestId("acf-row")).toHaveCount(2);
    await dialog.getByTestId("acf-export").click();
    await expect(app.page.getByText(/Exported 2 items to/)).toBeVisible();

    const csv = await readFile(join(app.sandbox.root, "items.csv"), "utf8");
    const iso = (seconds: number) => new Date(seconds * 1000).toISOString().replace(".000", "");
    expect(csv).toBe(
      [
        "Workshop ID,Mod,Source,Updated,Touched,Size (bytes),Active",
        `${CMD_ITEM},"Cmd, ""Quoted"" Mod",SteamCMD,${iso(1_650_000_000)},${iso(1_650_000_100)},4096,false`,
        `2000000002,,SteamCMD,${iso(1_650_000_001)},,10,false`,
        "",
      ].join("\r\n"),
    );
  });
});

test.describe("removing", () => {
  test.use({ steamHelperReport: { status: "done", unsubscribed: [STEAM_ITEM], failed: [] } });

  test("deletes the mod of a SteamCMD item after asking", async ({ app }) => {
    const dialog = await openDialog(app);
    const folder = join(app.sandbox.gameDir, "Mods", CMD_ITEM);
    await expect(dialog.getByTestId("acf-delete")).toBeDisabled();
    await expect(dialog.getByTestId("acf-unsubscribe")).toBeDisabled();
    // An item whose mod isn't installed can't be removed from here.
    await itemRow(dialog, NOT_INSTALLED).getByRole("checkbox").click();
    await expect(dialog.getByTestId("acf-delete")).toBeDisabled();
    await itemRow(dialog, NOT_INSTALLED).getByRole("checkbox").click();

    await itemRow(dialog, CMD_ITEM).getByRole("checkbox").click();
    await dialog.getByTestId("acf-delete").click();
    await expect(app.page.getByTestId("delete-list")).toContainText(CMD_MOD_NAME);
    await app.page.getByRole("button", { name: "Cancel" }).click();
    await access(folder);

    await dialog.getByTestId("acf-delete").click();
    await app.page.getByRole("button", { name: "Delete", exact: true }).click();
    await expect(app.page.getByText("to the recycle bin")).toBeVisible();
    await expect(modRow(app.page, "inactive", CMD_MOD_ID)).toHaveCount(0);
    // Windows takes the folder out a moment after the move to the recycle bin returns.
    await expect
      .poll(() =>
        access(folder).then(
          () => true,
          () => false,
        ),
      )
      .toBe(false);
  });

  test("unsubscribes from the mod of a Steam item after asking", async ({ app }) => {
    const dialog = await openDialog(app);
    await itemRow(dialog, STEAM_ITEM).getByRole("checkbox").click();
    await expect(dialog.getByTestId("acf-delete")).toBeDisabled();
    await dialog.getByTestId("acf-unsubscribe").click();
    await expect(app.page.getByTestId("unsubscribe-list")).toContainText("Test Workshop Mod");
    await app.page.getByRole("button", { name: "Unsubscribe", exact: true }).click();
    await expect(app.page.getByText("Steam will remove them shortly")).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-unsubscribe",
      "294100",
      STEAM_ITEM,
    ]);
  });
});
