import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds } from "./sandbox";
import { button, chooseMenuItem, listIds, modRow } from "./ui";

const ODDCASE = "test.mod.oddcase";

test.use({ dialogFile: "snapshot.xml" });

async function save(app: App, mods: number) {
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText(`Saved ${mods} active mods`).first()).toBeVisible();
}

/** Opens the history, checks how many entries it lists, and closes it. */
async function expectEntries(app: App, count: number) {
  await chooseMenuItem(app.page, "File", "History…");
  const dialog = app.page.getByRole("dialog", { name: "History" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId("history-entry")).toHaveCount(count);
  await app.page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
}

test("History starts empty", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "History…");
  await expect(app.page.getByText("No saved lists yet")).toBeVisible();
});

test("Saving adds a snapshot only when the list changed", async ({ app }) => {
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);
  await expectEntries(app, 1);

  await save(app, INITIAL_ACTIVE.length + 1);
  await expectEntries(app, 1);

  await modRow(app.page, "active", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length);
  await expectEntries(app, 2);
});

test("Restore loads an older list without writing it to the game", async ({ app }) => {
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);
  await modRow(app.page, "active", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);

  await chooseMenuItem(app.page, "File", "History…");
  const dialog = app.page.getByRole("dialog", { name: "History" });
  const [newest, older] = await dialog.getByTestId("history-entry").all();
  await expect(newest).toContainText("+0 / -0");
  await expect(older).toContainText("+1 / -0");
  await older.getByRole("button", { name: "Restore" }).click();

  await expect(app.page.getByText(/Restored list from .*Save to apply/)).toBeVisible();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => listIds(app.page, "active")).toContain(ODDCASE);
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
  expect(activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"))).toEqual(INITIAL_ACTIVE);
});

/** Opens the history and returns its dialog. */
async function openHistory(app: App) {
  await chooseMenuItem(app.page, "File", "History…");
  const dialog = app.page.getByRole("dialog", { name: "History" });
  await expect(dialog).toBeVisible();
  return dialog;
}

test("Two lists can be compared", async ({ app }) => {
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);
  await modRow(app.page, "active", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length);

  const dialog = await openHistory(app);
  await expect(dialog.getByTestId("history-compare")).toHaveCount(0);
  const [newest, older] = await dialog.getByTestId("history-entry").all();
  await newest.getByRole("checkbox", { name: "Compare" }).click();
  await expect(dialog.getByTestId("history-compare")).toHaveCount(0);
  await older.getByRole("checkbox", { name: "Compare" }).click();

  const compare = dialog.getByTestId("history-compare");
  await expect(compare).toBeVisible();
  await expect(compare.getByTestId("history-removed")).toContainText("Removed (1)");
  await expect(compare.getByTestId("history-removed").getByTestId("history-diff-mod")).toHaveCount(
    1,
  );
  await expect(compare.getByTestId("history-added")).toHaveCount(0);
  await expect(compare.getByTestId("history-reordered")).toHaveCount(0);
  await expect(compare.getByTestId("history-compare-installed")).toContainText(
    "1 are installed now and 0 are not",
  );

  // Picking the same list again leaves nothing to compare.
  await older.getByRole("checkbox", { name: "Compare" }).click();
  await expect(compare).toHaveCount(0);
});

test("A note is saved with its list", async ({ app }) => {
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);

  let dialog = await openHistory(app);
  const note = dialog.getByTestId("history-entry").getByRole("textbox", { name: "Note" });
  await expect(note).toHaveValue("");
  await note.fill("  before the big update ");
  await note.press("Enter");
  await app.page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);

  dialog = await openHistory(app);
  await expect(
    dialog.getByTestId("history-entry").getByRole("textbox", { name: "Note" }),
  ).toHaveValue("before the big update");

  const folder = join(app.sandbox.configDir, "rimworld", "history");
  const [file] = await readdir(folder);
  expect(JSON.parse(await readFile(join(folder, file), "utf8")).note).toBe("before the big update");
});

test("A list can be exported as a mod list file", async ({ app }) => {
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);
  await modRow(app.page, "active", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length);

  const dialog = await openHistory(app);
  const [, older] = await dialog.getByTestId("history-entry").all();
  await older.getByRole("button", { name: "Export" }).click();

  await expect(app.page.getByText(`Exported ${INITIAL_ACTIVE.length + 1} mods`)).toBeVisible();
  const ids = activeIds(await readFile(join(app.sandbox.root, "snapshot.xml"), "utf8"));
  expect([...ids].sort()).toEqual([...INITIAL_ACTIVE, ODDCASE].sort());
});

test("How many lists are kept can be changed", async ({ app }) => {
  let dialog = await openHistory(app);
  const limit = dialog.getByRole("spinbutton", { name: "Lists to keep" });
  await expect(limit).toHaveValue("100");
  await limit.fill("2");
  await limit.press("Enter");
  await app.page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);

  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);
  await modRow(app.page, "active", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length);
  await modRow(app.page, "inactive", ODDCASE).dblclick();
  await save(app, INITIAL_ACTIVE.length + 1);

  dialog = await openHistory(app);
  await expect(dialog.getByTestId("history-entry")).toHaveCount(2);
  await expect(dialog.getByRole("spinbutton", { name: "Lists to keep" })).toHaveValue("2");
});
