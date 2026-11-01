import { expect, test, type App } from "./app";
import { addMod, openedUrls } from "./sandbox";
import { button, modRow } from "./ui";

const SIZE = /^Size:\s*\d+(\.\d)? (B|KB|MB)$/;

async function select(app: App, list: "active" | "inactive", id: string) {
  await modRow(app.page, list, id).click();
}

function details(app: App) {
  return app.page.locator("aside");
}

test("a mod with preview, description and web page shows them", async ({ app }) => {
  await select(app, "active", "test.mod.a");
  const panel = details(app);

  const preview = panel.getByTestId("mod-preview");
  await expect(preview).toBeVisible();
  await expect
    .poll(() => preview.evaluate((img) => (img as HTMLImageElement).naturalWidth))
    .toBeGreaterThan(0);

  // Rich text tags are formatting, not text; line breaks stay.
  const description = panel.getByTestId("mod-description");
  await expect(description).toHaveText("Test Mod A adds fake things.\nSecond line.");
  await expect(description).toHaveCSS("white-space", "pre-wrap");
  await expect(panel.getByRole("button", { name: /Show more/ })).toHaveCount(0);

  await expect(
    panel.getByRole("button", { name: "https://example.test/test-mod-a" }),
  ).toBeVisible();
  await expect(panel.getByText(SIZE)).toBeVisible();
});

test("a description keeps its formatting and its web links open in the browser", async ({
  app,
}) => {
  await addMod(app.sandbox, "formatted", {
    name: "Formatted Mod",
    packageId: "test.mod.formatted",
    description:
      "&lt;b&gt;Bold&lt;/b&gt; and [i]italic[/i]\n[url=https://example.test/docs]Docs[/url] " +
      "[url=javascript:alert(1)]Unsafe[/url] and &lt;script&gt;x&lt;/script&gt;\n" +
      "[list][*]One[*]Two[/list]",
  });
  await button(app.page, "Rescan").click();
  await select(app, "inactive", "test.mod.formatted");
  const description = details(app).getByTestId("mod-description");
  await expect(description.locator("span.font-bold")).toHaveText("Bold");
  await expect(description.locator("li")).toHaveText(["One", "Two"]);
  await expect(description).toContainText("<script>x</script>");
  await expect(description.getByRole("link")).toHaveCount(1);
  await description.getByRole("link", { name: "Docs" }).click();
  await expect.poll(() => openedUrls(app.sandbox)).toEqual(["https://example.test/docs"]);
});

test("the summary shows above the description and in the row's tooltip", async ({ app }) => {
  await addMod(app.sandbox, "summarized", {
    name: "Summarized Mod",
    packageId: "test.mod.summarized",
    description:
      "[h1]Features[/h1]\n[b]Summarized Mod[/b] adds a new trader. It also adds events.\nSecond line.",
  });
  await button(app.page, "Rescan").click();
  await select(app, "inactive", "test.mod.summarized");
  await expect(details(app).getByTestId("mod-summary")).toHaveText(
    "Summarized Mod adds a new trader.",
  );
  // The click left the pointer on the row and closed any tooltip; it must enter the row again to open one.
  await app.page.mouse.move(400, 500, { steps: 5 });
  await modRow(app.page, "inactive", "test.mod.summarized").hover();
  await expect(app.page.getByTestId("mod-tooltip-summary")).toHaveText(
    "Summarized Mod adds a new trader.",
  );
});

test("a mod without a description shows no summary", async ({ app }) => {
  await select(app, "active", "test.mod.workshop");
  await expect(details(app).getByTestId("mod-summary")).toHaveCount(0);
});

test("game-specific fields from the mod are listed with humanized labels", async ({ app }) => {
  await select(app, "active", "test.mod.workshop");
  const panel = details(app);
  await expect(panel.getByText("Package id:")).toBeVisible();
  await expect(panel.getByText("test.mod.workshop").last()).toBeVisible();
  await expect(panel.getByText("Workshop id:")).toBeVisible();
  await expect(panel.getByText("1000000001", { exact: true })).toBeVisible();
});

test("a mod without preview, description or web page still renders cleanly", async ({ app }) => {
  await select(app, "active", "test.mod.workshop");
  const panel = details(app);
  await expect(panel.getByRole("heading", { name: "Test Workshop Mod" })).toBeVisible();
  await expect(panel.getByText(SIZE)).toBeVisible();
  await expect(panel.getByTestId("mod-preview")).toHaveCount(0);
  await expect(panel.getByTestId("mod-description")).toHaveCount(0);
  await expect(panel.getByRole("button", { name: /^https?:/ })).toHaveCount(0);
});

test("switching mods drops the previous preview", async ({ app }) => {
  await select(app, "active", "test.mod.a");
  await expect(details(app).getByTestId("mod-preview")).toBeVisible();
  await select(app, "active", "test.mod.workshop");
  await expect(details(app).getByTestId("mod-preview")).toHaveCount(0);
  await select(app, "inactive", "test.mod.oddcase");
  await expect(details(app).getByTestId("mod-preview")).toBeVisible();
});

test("a long description is collapsed until Show more", async ({ app }) => {
  const lines = Array.from({ length: 12 }, (_, i) => `Line number ${i + 1}`).join("\n");
  await addMod(app.sandbox, "wordy", {
    name: "Wordy Mod",
    packageId: "test.mod.wordy",
    description: lines,
  });
  await button(app.page, "Rescan").click();
  await select(app, "inactive", "test.mod.wordy");

  const description = details(app).getByTestId("mod-description");
  const collapsedHeight = await description.evaluate((el) => el.getBoundingClientRect().height);
  await button(app.page, "Show more").click();
  await expect(button(app.page, "Show less")).toBeVisible();
  const expandedHeight = await description.evaluate((el) => el.getBoundingClientRect().height);
  expect(expandedHeight).toBeGreaterThan(collapsedHeight);
  await button(app.page, "Show less").click();
  await expect(button(app.page, "Show more")).toBeVisible();
});

test("the description for the game's version wins over the general one", async ({ app }) => {
  await addMod(app.sandbox, "versioned", {
    name: "Versioned Mod",
    packageId: "test.mod.versioned",
    description: "General description.",
    descriptionsByVersion: "<v1.5>For the old game.</v1.5><v1.7>For this game.</v1.7>",
  });
  await button(app.page, "Rescan").click();
  await select(app, "inactive", "test.mod.versioned");
  await expect(details(app).getByTestId("mod-description")).toHaveText("For this game.");
});
