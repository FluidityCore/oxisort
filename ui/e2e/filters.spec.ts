import type { Page } from "@playwright/test";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE } from "./sandbox";
import { listIds, modRow } from "./ui";

function filterButton(page: Page, list: "active" | "inactive", name: string) {
  return page
    .getByTestId(`${list}-list`)
    .getByRole("group", { name: "Filters" })
    .getByRole("button", { name: new RegExp(name, "i") });
}

test("a source filter narrows the list and can be turned off", async ({ app }) => {
  await filterButton(app.page, "active", "Workshop").click();
  await expect.poll(() => listIds(app.page, "active")).toEqual(["test.mod.workshop"]);
  await expect(app.page.getByTestId("active-list").getByTestId("list-count")).toHaveText("(1 / 4)");

  await filterButton(app.page, "active", "Official").click();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.workshop", "ludeon.rimworld.biotech"]);

  await filterButton(app.page, "active", "Workshop").click();
  await filterButton(app.page, "active", "Official").click();
  await expect.poll(() => listIds(app.page, "active")).toEqual(INITIAL_ACTIVE);
});

test("the errors filter shows only mods with errors", async ({ app }) => {
  // Without its dependency, test.mod.a has an error.
  await modRow(app.page, "active", "test.mod.workshop").dblclick();
  await filterButton(app.page, "active", "Errors").click();
  await expect(filterButton(app.page, "active", "Errors")).toHaveAttribute("aria-pressed", "true");
  await expect.poll(() => listIds(app.page, "active")).toEqual(["test.mod.a"]);
});

test("mods can still be moved by double-click while a list is filtered", async ({ app }) => {
  await filterButton(app.page, "inactive", "Local").click();
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();
  await expect.poll(() => listIds(app.page, "inactive")).toEqual([]);
});

const ACTIVE = ["ludeon.rimworld", "test.mod.a", "test.mod.workshop", "ludeon.rimworld.biotech"];

function activeList(page: Page) {
  return page.getByTestId("active-list");
}

/** Opens the filter panel of the active list. */
async function openPanel(page: Page) {
  await activeList(page).getByRole("button", { name: "More filters" }).click();
  return page.getByRole("dialog", { name: "Filters" });
}

async function tagMod(app: App, id: string, tags: string[]) {
  await modRow(app.page, "active", id).click();
  for (const tag of tags) {
    await app.page.getByLabel("New tag").fill(tag);
    await app.page.getByLabel("New tag").press("Enter");
  }
}

test("the search looks in the chosen field", async ({ app }) => {
  const { page } = app;
  const search = activeList(page).getByPlaceholder("Search…");
  const field = activeList(page).getByLabel("Search in");

  await search.fill("alice");
  await expect.poll(() => listIds(page, "active")).toEqual(["test.mod.workshop"]);

  await field.selectOption("name");
  await expect.poll(() => listIds(page, "active")).toEqual([]);

  await search.fill("biotech");
  await expect.poll(() => listIds(page, "active")).toEqual(["ludeon.rimworld.biotech"]);

  await field.selectOption("packageId");
  await search.fill("test.mod.a");
  await expect.poll(() => listIds(page, "active")).toEqual(["test.mod.a"]);

  await field.selectOption("workshopId");
  await search.fill("1000000001");
  await expect.poll(() => listIds(page, "active")).toEqual(["test.mod.workshop"]);
});

test("the type filter tells C# mods from XML-only ones", async ({ app }) => {
  const { page } = app;
  const panel = await openPanel(page);

  await panel.getByRole("button", { name: "C#", exact: true }).click();
  await expect.poll(() => listIds(page, "active")).toEqual(["test.mod.workshop"]);

  await panel.getByRole("button", { name: "XML only" }).click();
  await expect
    .poll(() => listIds(page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.a", "ludeon.rimworld.biotech"]);

  await panel.getByRole("group", { name: "Type" }).getByRole("button", { name: "All" }).click();
  await expect.poll(() => listIds(page, "active")).toEqual(ACTIVE);
});

test("tags filter with any or all of them, or with none", async ({ app }) => {
  const { page } = app;
  await tagMod(app, "test.mod.a", ["qol", "visual"]);
  await tagMod(app, "test.mod.workshop", ["qol"]);
  const panel = await openPanel(page);

  await panel.getByRole("button", { name: "qol", exact: true }).click();
  await panel.getByRole("button", { name: "visual", exact: true }).click();
  await expect.poll(() => listIds(page, "active")).toEqual(["test.mod.a", "test.mod.workshop"]);

  await panel
    .getByRole("group", { name: "Match tags" })
    .getByRole("button", { name: "All" })
    .click();
  await expect.poll(() => listIds(page, "active")).toEqual(["test.mod.a"]);

  await panel.getByRole("button", { name: "qol", exact: true }).click();
  await panel.getByRole("button", { name: "visual", exact: true }).click();
  await panel.getByRole("button", { name: "No tags" }).click();
  await expect
    .poll(() => listIds(page, "active"))
    .toEqual(["ludeon.rimworld", "ludeon.rimworld.biotech"]);
});

test("the color filter shows the mods with that color", async ({ app }) => {
  const { page } = app;
  await modRow(page, "active", "test.mod.a").click();
  await page.getByRole("button", { name: "Color red" }).click();
  const panel = await openPanel(page);

  await panel.getByRole("button", { name: "Filter by red" }).click();
  await expect.poll(() => listIds(page, "active")).toEqual(["test.mod.a"]);

  await panel.getByRole("button", { name: "Filter by red" }).click();
  await panel.getByRole("button", { name: "No color" }).click();
  await expect
    .poll(() => listIds(page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.workshop", "ludeon.rimworld.biotech"]);
});

test("filtered mods can be dimmed instead of hidden", async ({ app }) => {
  const { page } = app;
  const panel = await openPanel(page);
  await panel.getByRole("button", { name: "C#", exact: true }).click();
  await panel.getByRole("button", { name: "Dim" }).click();

  await expect.poll(() => listIds(page, "active")).toEqual(ACTIVE);
  await expect(modRow(page, "active", "test.mod.workshop")).not.toHaveAttribute("data-dimmed");
  await expect(modRow(page, "active", "test.mod.a")).toHaveAttribute("data-dimmed", "true");
  await expect(activeList(page).getByTestId("list-count")).toHaveText("(1 / 4)");
});

test("the filters are remembered after a reload, but not the search text", async ({ app }) => {
  const { page } = app;
  const panel = await openPanel(page);
  await panel.getByRole("button", { name: "XML only" }).click();
  await activeList(page).getByLabel("Search in").selectOption("author");
  await activeList(page).getByPlaceholder("Search…").fill("alice");

  await page.reload();
  await expect(modRow(page, "active", "test.mod.a")).toBeVisible();
  await expect(activeList(page).getByPlaceholder("Search…")).toHaveValue("");
  await expect(activeList(page).getByLabel("Search in")).toHaveValue("author");
  await expect
    .poll(() => listIds(page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.a", "ludeon.rimworld.biotech"]);
});
