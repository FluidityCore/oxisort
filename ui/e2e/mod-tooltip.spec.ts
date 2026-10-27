import { expect, test } from "./app";
import { modRow } from "./ui";

const MOD = "test.mod.a";
// Longer than the tooltip's hover delay, so a tooltip that should show has had time to.
const HOVER_WAIT_MS = 1000;

test("hovering a row shows the mod's data", async ({ app }) => {
  await modRow(app.page, "active", MOD).hover();
  const tooltip = app.page.getByTestId("mod-tooltip");
  await expect(tooltip).toBeVisible();
  await expect(tooltip).toContainText("Test Mod A");
  await expect(tooltip).toContainText(MOD);
  await expect(tooltip).toContainText("Path:");
  await expect(tooltip).toContainText(/Size: \d+(\.\d)? (B|KB|MB)/);
  await expect(tooltip).toContainText("Modified:");
});

test("the tooltip waits for the hover delay and goes away with the pointer", async ({ app }) => {
  await modRow(app.page, "active", MOD).hover();
  await expect(app.page.getByTestId("mod-tooltip")).toHaveCount(0);
  await expect(app.page.getByTestId("mod-tooltip")).toBeVisible();
  await app.page.mouse.move(400, 500, { steps: 5 });
  await app.page.mouse.move(420, 520);
  await expect(app.page.getByTestId("mod-tooltip")).toHaveCount(0);
});

test("no tooltip shows during a drag", async ({ app }) => {
  const { page } = app;
  const source = modRow(page, "active", MOD);
  const target = modRow(page, "active", "test.mod.workshop");
  const from = await source.boundingBox();
  const to = await target.boundingBox();
  if (!from || !to) throw new Error("rows are not visible");
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(from.x + from.width / 2 + 10, from.y + from.height / 2 + 10, { steps: 3 });
  await expect(source).toHaveCSS("opacity", "0.6");
  // Rest over another row, longer than the hover delay, with the drag still going.
  await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 10 });
  await page.waitForTimeout(HOVER_WAIT_MS);
  await expect(page.getByTestId("mod-tooltip")).toHaveCount(0);
  await page.mouse.up();
});

test("no tooltip shows while the context menu is open", async ({ app }) => {
  await modRow(app.page, "active", MOD).click({ button: "right" });
  await expect(app.page.getByRole("menu")).toBeVisible();
  await app.page.waitForTimeout(HOVER_WAIT_MS);
  await expect(app.page.getByTestId("mod-tooltip")).toHaveCount(0);
});
