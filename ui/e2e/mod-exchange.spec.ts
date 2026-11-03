import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE } from "./sandbox";
import { chooseMenuItem, listIds, modRow } from "./ui";

const MOD = "test.mod.a";
test.use({ dialogFile: "mods.json" });

type ExportedContext = {
  instructions: string;
  mods: {
    id: string;
    active: boolean;
    position: number | null;
    tags: string[];
    color: string | null;
    comment: string;
  }[];
};

async function exportJson(app: App): Promise<ExportedContext> {
  await chooseMenuItem(app.page, "File", "Export mods as JSON…");
  await expect(app.page.getByText("Mods exported to", { exact: false })).toBeVisible();
  return JSON.parse(await readFile(join(app.sandbox.root, "mods.json"), "utf8")) as ExportedContext;
}

async function importJson(app: App, value: unknown) {
  await writeFile(join(app.sandbox.root, "mods.json"), JSON.stringify(value));
  await chooseMenuItem(app.page, "File", "Import notes from JSON…");
}

async function savedNote(app: App) {
  const path = join(app.sandbox.configDir, "rimworld", "list-notes.json");
  const saved = JSON.parse(await readFile(path, "utf8")) as {
    mods: Record<string, { color: string | null; tags: string[]; comment: string }>;
  };
  return saved.mods[MOD];
}

test("export, edit and confirm imports notes without changing the active list", async ({ app }) => {
  const before = await readFile(app.sandbox.modsConfigPath, "utf8");
  const context = await exportJson(app);
  expect(context.instructions).toContain("edit only tags");
  expect(context.mods.map((mod) => mod.id)).toContain("test.mod.oddcase");
  // Every scanned copy is exported, and copies sharing an id must carry the same note.
  const copies = context.mods.filter((mod) => mod.id === MOD);
  expect(copies.length).toBeGreaterThan(0);
  for (const copy of copies) {
    Object.assign(copy, {
      tags: ["reviewed"],
      color: "green",
      comment: "Checked",
      active: false,
      position: 999,
    });
  }
  await importJson(app, context);
  const dialog = app.page.getByTestId("notes-import-preview");
  await expect(dialog.getByText("Added tags: reviewed")).toBeVisible();
  await expect(modRow(app.page, "active", MOD).getByTestId("row-tag")).toHaveCount(0);
  await dialog.getByRole("button", { name: "Apply notes", exact: true }).click();
  await expect(dialog).not.toBeVisible();
  await expect(modRow(app.page, "active", MOD)).toHaveAttribute("data-color", "green");
  await expect
    .poll(() => savedNote(app))
    .toEqual({ tags: ["reviewed"], color: "green", comment: "Checked" });
  expect(await listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
  expect(await readFile(app.sandbox.modsConfigPath, "utf8")).toBe(before);
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("canceling the preview keeps notes unchanged", async ({ app }) => {
  await importJson(app, { mods: [{ id: MOD, tags: ["cancelled"], color: "red" }] });
  const dialog = app.page.getByTestId("notes-import-preview");
  await expect(dialog.getByText("Added tags: cancelled")).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(dialog).not.toBeVisible();
  await expect(modRow(app.page, "active", MOD).getByTestId("row-tag")).toHaveCount(0);
  await expect(modRow(app.page, "active", MOD)).not.toHaveAttribute("data-color", "red");
});

test("unknown ids block the complete import", async ({ app }) => {
  await importJson(app, {
    mods: [
      { id: MOD, tags: ["blocked"] },
      { id: "unknown.mod", comment: "unknown" },
    ],
  });
  const dialog = app.page.getByTestId("notes-import-preview");
  await expect(dialog.getByRole("alert")).toHaveText(
    "Unknown mod ids: unknown.mod. Nothing will be applied.",
  );
  await expect(dialog.getByRole("button", { name: "Apply notes", exact: true })).toBeDisabled();
  await expect(modRow(app.page, "active", MOD).getByTestId("row-tag")).toHaveCount(0);
});

test("malformed JSON reports an error without opening a preview", async ({ app }) => {
  await writeFile(join(app.sandbox.root, "mods.json"), "{malformed");
  await chooseMenuItem(app.page, "File", "Import notes from JSON…");
  await expect(app.page.getByText("Invalid notes JSON:", { exact: false })).toBeVisible();
  await expect(app.page.getByTestId("notes-import-preview")).toHaveCount(0);
  expect(await listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
});

test("Markdown export includes the instructions and inactive mods", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Export mods as Markdown…");
  await expect(app.page.getByText("Mods exported to", { exact: false })).toBeVisible();
  const text = await readFile(join(app.sandbox.root, "mods.json"), "utf8");
  expect(text).toContain("# Oxisort");
  expect(text).toContain("edit only tags");
  expect(text).toContain("test.mod.oddcase");
  expect(text).toContain(
    "| id | name | authors | source | active | position | summary | tags | color | comment |",
  );
});
