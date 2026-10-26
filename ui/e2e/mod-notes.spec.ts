import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, listIds, modRow } from "./ui";

const MOD = "test.mod.a";

type SavedNotes = {
  mods: Record<string, { color: string | null; tags: string[]; comment: string }>;
};

async function savedNotes(app: App): Promise<SavedNotes> {
  const path = join(app.sandbox.configDir, "rimworld", "list-notes.json");
  return JSON.parse(await readFile(path, "utf8")) as SavedNotes;
}

async function annotate(app: App) {
  await modRow(app.page, "active", MOD).click();
  await app.page.getByRole("button", { name: "Color red" }).click();
  await app.page.getByLabel("New tag").fill("qol");
  await app.page.getByLabel("New tag").press("Enter");
  await comment(app).fill("needs a patch");
  await comment(app).blur();
}

/** The comment field (not the row icon that says a mod has one). */
function comment(app: App) {
  return app.page.getByRole("textbox", { name: "Comment" });
}

function row(app: App) {
  return modRow(app.page, "active", MOD);
}

test("a mod gets a color, a tag and a comment shown in its row", async ({ app }) => {
  await annotate(app);
  await expect(row(app)).toHaveAttribute("data-color", "red");
  await expect(row(app).getByTestId("row-tag")).toHaveText("qol");
  await expect(row(app).getByTestId("row-note")).toHaveAttribute("title", "needs a patch");
  await expect
    .poll(async () => (await savedNotes(app)).mods[MOD])
    .toEqual({ color: "red", tags: ["qol"], comment: "needs a patch" });
  // Notes are not part of the game's list: nothing to save.
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("color, tags and comment persist after a rescan", async ({ app }) => {
  await annotate(app);
  await expect(row(app).getByTestId("row-note")).toBeVisible();

  await button(app.page, "Rescan").click();
  await expect(row(app)).toHaveAttribute("data-color", "red");
  await expect(row(app).getByTestId("row-tag")).toHaveText("qol");
  await row(app).click();
  await expect(comment(app)).toHaveValue("needs a patch");
});

test("clearing everything forgets the note", async ({ app }) => {
  await annotate(app);
  await expect.poll(async () => Object.keys((await savedNotes(app)).mods)).toEqual([MOD]);

  await app.page.getByRole("button", { name: "Clear", exact: true }).click();
  await app.page.getByRole("button", { name: "Remove tag qol" }).click();
  await comment(app).fill("");
  await comment(app).blur();
  await expect.poll(async () => Object.keys((await savedNotes(app)).mods)).toEqual([]);
  await expect(row(app).getByTestId("row-tag")).toHaveCount(0);
});

test("the mod menu opens the notes editor", async ({ app }) => {
  await row(app).click({ button: "right" });
  await app.page.getByRole("menuitem", { name: "Notes…" }).click();
  const dialog = app.page.getByRole("dialog", { name: "Notes" });
  await dialog.getByRole("button", { name: "Color blue" }).click();
  await dialog.getByLabel("New tag").fill("ui");
  await dialog.getByLabel("New tag").press("Enter");
  await expect(row(app)).toHaveAttribute("data-color", "blue");
  await expect(row(app).getByTestId("row-tag")).toHaveText("ui");
});

test("the search also matches tags", async ({ app }) => {
  await annotate(app);
  await app.page.getByTestId("active-list").getByPlaceholder("Search…").fill("qol");
  await expect.poll(() => listIds(app.page, "active")).toEqual([MOD]);
});
