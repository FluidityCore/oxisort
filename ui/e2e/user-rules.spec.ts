import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, issuesToggle, listIds, modRow } from "./ui";

const ODD = "test.mod.oddcase";
const WORKSHOP = "test.mod.workshop";

async function readJson(app: App, name: string): Promise<unknown> {
  const text = await readFile(join(app.sandbox.configDir, "rimworld", name), "utf8");
  return JSON.parse(text);
}

/** Opens the odd-case mod's rules from the context menu of its active row. */
async function openOddCaseRules(app: App) {
  await modRow(app.page, "active", ODD).click({ button: "right" });
  await app.page.getByRole("menuitem", { name: "Edit rules…" }).click();
  const dialog = app.page.getByRole("dialog", { name: "Rules" });
  await expect(dialog).toContainText("Rules for Odd Case");
  return dialog;
}

/** Whether the odd-case mod loads before (`"before"`) or after the Workshop mod. */
async function oddLoads(app: App): Promise<"before" | "after" | "missing"> {
  const ids = await listIds(app.page, "active");
  if (!ids.includes(ODD) || !ids.includes(WORKSHOP)) return "missing";
  return ids.indexOf(ODD) < ids.indexOf(WORKSHOP) ? "before" : "after";
}

test.describe("a community relation", () => {
  test.use({
    communityRules: {
      timestamp: 0,
      rules: { "Test.Mod.OddCase": { loadBefore: { [WORKSHOP]: {} } } },
    },
  });

  test("a user relation beats it when sorting", async ({ app }) => {
    await modRow(app.page, "inactive", ODD).dblclick();
    await button(app.page, "Sort").click();
    await expect.poll(() => oddLoads(app)).toBe("before");

    const dialog = await openOddCaseRules(app);
    await expect(dialog.getByRole("region", { name: "Load before" })).toContainText("Community");
    await dialog.getByRole("textbox", { name: "Add to Load after", exact: true }).fill(WORKSHOP);
    await dialog.getByRole("button", { name: /^Test Workshop Mod/ }).click();
    await expect(dialog.getByRole("region", { name: "Load after" })).toContainText("You");
    await dialog.getByRole("button", { name: "Sort now" }).click();

    await expect(dialog).toBeHidden();
    await expect.poll(() => oddLoads(app)).toBe("after");
    expect(await readJson(app, "user-rules.json")).toMatchObject({
      relations: { [ODD]: { load_after: [WORKSHOP] } },
    });
  });
});

test.describe("a community tier", () => {
  test.use({
    communityRules: { timestamp: 0, rules: { "Test.Mod.OddCase": { loadTop: { value: true } } } },
  });

  test("a user tier replaces it", async ({ app }) => {
    await modRow(app.page, "inactive", ODD).dblclick();
    const dialog = await openOddCaseRules(app);
    await expect(dialog.getByRole("region", { name: "Tier" })).toContainText(
      "Community: frameworks",
    );
    await dialog.getByRole("button", { name: "load last", exact: true }).click();
    await expect(dialog.getByRole("button", { name: "load last", exact: true })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await dialog.getByRole("button", { name: "Sort now" }).click();

    await expect(dialog).toBeHidden();
    await expect.poll(() => oddLoads(app)).toBe("after");
  });
});

test.describe("ignoring issues", () => {
  const orderRow = (app: App) =>
    app.page.getByTestId("issue-row").filter({ hasText: "Should load after" });
  const duplicateRow = (app: App) =>
    app.page.getByTestId("issue-row").filter({ hasText: "Installed 2 times" });

  async function ignoreFirst(app: App, row: ReturnType<typeof orderRow>, item: string) {
    await row.getByRole("button", { name: "Ignore" }).click();
    await app.page.getByRole("menuitem", { name: item }).click();
  }

  test("ignoring an issue hides it until it is restored", async ({ app }) => {
    await issuesToggle(app.page).click();
    await expect(orderRow(app)).toHaveCount(1);
    await ignoreFirst(app, orderRow(app), "Ignore this issue");

    await expect(orderRow(app)).toHaveCount(0);
    await expect(duplicateRow(app)).toHaveCount(1);
    expect(await readJson(app, "ignored-issues.json")).toEqual([
      { mod_id: "test.mod.a", kind: "OrderViolation" },
    ]);

    await button(app.page, "Rescan").click();
    await expect(button(app.page, "1 ignored")).toBeVisible();
    await issuesToggle(app.page).click();
    await expect(orderRow(app)).toHaveCount(0);

    await button(app.page, "1 ignored").click();
    const dialog = app.page.getByRole("dialog", { name: "Rules" });
    await expect(dialog.getByTestId("ignored-list")).toContainText("Test Mod A · Wrong load order");
    await dialog.getByRole("button", { name: /^Stop ignoring/ }).click();
    await expect(dialog.getByTestId("ignored-list")).toBeEmpty();
    await app.page.keyboard.press("Escape");

    await expect(orderRow(app)).toHaveCount(1);
    await expect(button(app.page, /ignored$/)).toHaveCount(0);
  });

  test("ignoring a mod hides every issue about it", async ({ app }) => {
    await issuesToggle(app.page).click();
    await expect(duplicateRow(app)).toHaveCount(1);
    await ignoreFirst(app, duplicateRow(app), "Ignore all issues of this mod");

    await expect(orderRow(app)).toHaveCount(0);
    await expect(duplicateRow(app)).toHaveCount(0);
    expect(await readJson(app, "ignored-issues.json")).toEqual([
      { mod_id: "test.mod.a", kind: "all" },
    ]);
  });
});
