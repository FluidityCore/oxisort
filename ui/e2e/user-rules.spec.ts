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

/** Opens a mod's rules from the context menu of its active row. */
async function openRules(app: App, id: string, name: string) {
  await modRow(app.page, "active", id).click({ button: "right" });
  await app.page.getByRole("menuitem", { name: "Edit rules…" }).click();
  const dialog = app.page.getByRole("dialog", { name: "Rules" });
  await expect(dialog).toContainText(`Rules for ${name}`);
  return dialog;
}

const openOddCaseRules = (app: App) => openRules(app, ODD, "Odd Case");

type Dialog = Awaited<ReturnType<typeof openRules>>;

/** Adds the Workshop mod to a section of the open rules (e.g. "Load after"). */
async function addWorkshop(dialog: Dialog, section: string) {
  await dialog.getByRole("textbox", { name: `Add to ${section}`, exact: true }).fill(WORKSHOP);
  await dialog.getByRole("button", { name: /^Test Workshop Mod/ }).click();
}

const commentBox = (dialog: Dialog) =>
  dialog.getByRole("textbox", { name: "Comment on Test Workshop Mod" });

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
    await addWorkshop(dialog, "Load after");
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

test.describe("a community relation the user repeats", () => {
  test.use({
    communityRules: {
      timestamp: 0,
      rules: { "Test.Mod.OddCase": { loadBefore: { [WORKSHOP]: {} } } },
    },
  });

  test("can be hidden, and repeating it is flagged", async ({ app }) => {
    await modRow(app.page, "inactive", ODD).dblclick();
    const dialog = await openOddCaseRules(app);
    const before = dialog.getByRole("region", { name: "Load before" });
    const toggle = dialog.getByRole("checkbox", { name: "Show community rules" });
    await expect(before).toContainText("Community");
    await toggle.click();
    await expect(before).not.toContainText("Community");
    await toggle.click();
    await expect(before).toContainText("Community");

    await addWorkshop(dialog, "Load before");
    await expect(before).toContainText("The community already says this");
  });
});

test("the rules a mod declares can be hidden", async ({ app }) => {
  const dialog = await openRules(app, "test.mod.a", "Test Mod A");
  const after = dialog.getByRole("region", { name: "Load after" });
  const toggle = dialog.getByRole("checkbox", { name: /^Show the mod's own rules/ });
  await expect(after).toContainText("About.xml");
  await toggle.click();
  await expect(after).not.toContainText("About.xml");
  await toggle.click();
  await expect(after).toContainText("About.xml");
});

test.describe("comments and forcing a mod to the top or bottom", () => {
  test("a comment is saved with its rule and goes with it", async ({ app }) => {
    await modRow(app.page, "inactive", ODD).dblclick();
    const dialog = await openOddCaseRules(app);
    await addWorkshop(dialog, "Load after");
    await commentBox(dialog).fill("Needs the workshop patch");
    await commentBox(dialog).press("Enter");
    const key = `load_after:${WORKSHOP}`;
    await expect
      .poll(() => readJson(app, "user-rule-comments.json"))
      .toEqual({ [ODD]: { [key]: "Needs the workshop patch" } });

    await app.page.keyboard.press("Escape");
    const again = await openOddCaseRules(app);
    await expect(commentBox(again)).toHaveValue("Needs the workshop patch");

    await again.getByRole("button", { name: "Remove Test Workshop Mod from Load after" }).click();
    await expect.poll(() => readJson(app, "user-rule-comments.json")).toEqual({});
  });

  test("forcing to the top or bottom changes the sort", async ({ app }) => {
    await modRow(app.page, "inactive", ODD).dblclick();
    let dialog = await openOddCaseRules(app);
    await dialog.getByRole("button", { name: "Force to bottom" }).click();
    await dialog.getByRole("button", { name: "Sort now" }).click();
    await expect.poll(() => oddLoads(app)).toBe("after");

    dialog = await openOddCaseRules(app);
    await dialog.getByRole("button", { name: "Force to top" }).click();
    await expect(dialog.getByRole("button", { name: "Force to top" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await dialog.getByRole("button", { name: "Sort now" }).click();
    await expect.poll(() => oddLoads(app)).toBe("before");
    expect(await readJson(app, "user-rules.json")).toMatchObject({
      tier_members: { frameworks: [ODD] },
    });
  });
});

test.describe("exporting and importing the rules", () => {
  test.use({ dialogFile: "rules-export.json" });

  const saved = async (app: App) => ({
    rules: await readJson(app, "user-rules.json"),
    comments: await readJson(app, "user-rule-comments.json"),
    ignored: await readJson(app, "ignored-issues.json"),
  });

  test("importing an export brings back the rules, comments and ignored issues", async ({
    app,
  }) => {
    await issuesToggle(app.page).click();
    const row = app.page.getByTestId("issue-row").filter({ hasText: "Should load after" });
    await row.getByRole("button", { name: "Ignore" }).click();
    await app.page.getByRole("menuitem", { name: "Ignore this issue" }).click();

    await modRow(app.page, "inactive", ODD).dblclick();
    const dialog = await openOddCaseRules(app);
    await addWorkshop(dialog, "Load after");
    await commentBox(dialog).fill("Keep me");
    await commentBox(dialog).press("Enter");
    await dialog.getByRole("button", { name: "Force to bottom" }).click();
    await expect.poll(() => readJson(app, "user-rule-comments.json")).not.toEqual({});
    const before = await saved(app);

    await dialog.getByRole("button", { name: "Export rules…" }).click();
    await expect(app.page.getByText("Rules exported to")).toBeVisible();
    const file = await readFile(join(app.sandbox.root, "rules-export.json"), "utf8");
    expect(JSON.parse(file)).toMatchObject(before);

    await dialog.getByRole("button", { name: "Remove Test Workshop Mod from Load after" }).click();
    await dialog.getByRole("button", { name: /^Stop ignoring/ }).click();
    await dialog.getByRole("button", { name: "Force to bottom" }).click();
    await expect.poll(() => readJson(app, "ignored-issues.json")).toEqual([]);

    await dialog.getByRole("button", { name: "Import rules…" }).click();
    await expect(app.page.getByText("Imported 2 rules and 1 ignored issues")).toBeVisible();
    await expect(commentBox(dialog)).toHaveValue("Keep me");
    await expect(dialog.getByTestId("ignored-list")).toContainText("Wrong load order");
    expect(await saved(app)).toEqual(before);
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
