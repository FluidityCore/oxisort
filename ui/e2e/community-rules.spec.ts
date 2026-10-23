import { expect, test } from "./app";
import { button, listIds, modRow } from "./ui";

test.use({
  communityRules: {
    timestamp: 0,
    rules: { "Test.Mod.OddCase": { loadTop: { value: true } } },
  },
});

test("Sort applies the cached community rules", async ({ app }) => {
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await button(app.page, "Sort").click();
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual([
      "ludeon.rimworld",
      "ludeon.rimworld.biotech",
      "test.mod.oddcase",
      "test.mod.workshop",
      "test.mod.a",
    ]);
});

test("the details show what the community rules say about a mod", async ({ app }) => {
  await modRow(app.page, "inactive", "test.mod.oddcase").click();
  const section = app.page.getByRole("region", { name: "Community rules" });
  await expect(section).toBeVisible();
  await expect(section).toContainText("frameworks");
});
