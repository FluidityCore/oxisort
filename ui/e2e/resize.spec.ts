import type { Page } from "@playwright/test";

import { expect, test } from "./app";
import { dragTo, listIds, modRow } from "./ui";

const LISTS_HANDLE = "Resize the inactive and active lists";
const DETAILS_HANDLE = "Resize the active list and the details";

const handle = (page: Page, name: string) => page.getByRole("separator", { name });
const widthOf = async (page: Page, testId: string) =>
  (await page.getByTestId(testId).boundingBox())?.width ?? 0;
const detailsWidth = async (page: Page) =>
  (await page.locator("aside").first().boundingBox())?.width ?? 0;

async function dragHandle(page: Page, name: string, dx: number) {
  const box = await handle(page, name).boundingBox();
  if (!box) throw new Error("the divider is not on screen");
  const x = box.x + box.width / 2;
  const y = box.y + box.height / 2;
  // The library finds the divider under the pointer as it moves, so land on it before pressing.
  await page.mouse.move(x - 2, y);
  await page.mouse.move(x, y, { steps: 2 });
  await page.mouse.down();
  await page.mouse.move(x + dx / 2, y, { steps: 5 });
  await page.mouse.move(x + dx, y, { steps: 5 });
  await page.mouse.up();
}

test("dragging the divider between the lists gives one more room than the other", async ({
  app,
}) => {
  const { page } = app;
  const [inactive, active] = [
    await widthOf(page, "inactive-list"),
    await widthOf(page, "active-list"),
  ];
  await dragHandle(page, LISTS_HANDLE, 120);
  await expect.poll(() => widthOf(page, "inactive-list")).toBeGreaterThan(inactive + 80);
  await expect.poll(() => widthOf(page, "active-list")).toBeLessThan(active - 80);
});

test("dragging the divider next to the details resizes the details panel", async ({ app }) => {
  const { page } = app;
  const before = await detailsWidth(page);
  await dragHandle(page, DETAILS_HANDLE, -100);
  await expect.poll(() => detailsWidth(page)).toBeGreaterThan(before + 60);
});

test("a list never gets narrower than its minimum", async ({ app }) => {
  const { page } = app;
  const box = await handle(page, LISTS_HANDLE).boundingBox();
  await dragHandle(page, LISTS_HANDLE, 20 - (box?.x ?? 0));
  await expect.poll(() => widthOf(page, "inactive-list")).toBeGreaterThanOrEqual(199);
  await expect.poll(() => widthOf(page, "inactive-list")).toBeLessThan(260);
});

test("the dividers move with the keyboard", async ({ app }) => {
  const { page } = app;
  const before = await widthOf(page, "inactive-list");
  await handle(page, LISTS_HANDLE).focus();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect.poll(() => widthOf(page, "inactive-list")).toBeGreaterThan(before);
});

test("double-clicking a divider restores the default sizes", async ({ app }) => {
  const { page } = app;
  const before = await widthOf(page, "inactive-list");
  await dragHandle(page, LISTS_HANDLE, 150);
  await expect.poll(() => widthOf(page, "inactive-list")).toBeGreaterThan(before + 100);
  const box = await handle(page, LISTS_HANDLE).boundingBox();
  await page.mouse.dblclick((box?.x ?? 0) + (box?.width ?? 0) / 2, (box?.y ?? 0) + 100);
  await expect.poll(() => widthOf(page, "inactive-list")).toBeCloseTo(before, -1);
});

test("the chosen sizes are remembered after a reload", async ({ app }) => {
  const { page } = app;
  const before = await widthOf(page, "inactive-list");
  await dragHandle(page, LISTS_HANDLE, 150);
  await expect.poll(() => widthOf(page, "inactive-list")).toBeGreaterThan(before + 100);
  const resized = await widthOf(page, "inactive-list");

  await page.reload();

  await expect(page.getByTestId("inactive-list")).toBeVisible();
  await expect.poll(() => widthOf(page, "inactive-list")).toBeCloseTo(resized, -1);
});

test("a mod can still be dragged between the lists after resizing", async ({ app }) => {
  const { page } = app;
  await dragHandle(page, LISTS_HANDLE, 100);
  await dragTo(
    page,
    modRow(page, "inactive", "test.mod.oddcase"),
    page.getByTestId("active-list"),
    "bottom",
  );
  await expect.poll(() => listIds(page, "active")).toContain("test.mod.oddcase");
  await expect.poll(() => listIds(page, "inactive")).toEqual([]);
});

test("the three panels fit at the 800 px minimum width", async ({ app }) => {
  const { page } = app;
  await page.setViewportSize({ width: 800, height: 700 });
  const widths = async () => [
    await widthOf(page, "inactive-list"),
    await widthOf(page, "active-list"),
    await detailsWidth(page),
  ];
  const total = async () => (await widths()).reduce((sum, width) => sum + width, 0);
  await expect.poll(total).toBeLessThanOrEqual(800);
  for (const width of await widths()) expect(width).toBeGreaterThanOrEqual(190);
});
