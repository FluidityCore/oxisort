import type { Locator, Page } from "@playwright/test";

type List = "active" | "inactive";

export function modRow(page: Page, list: List, id: string): Locator {
  return page.getByTestId(`${list}-list`).locator(`[data-mod-id="${id}"]`);
}

/** Mod ids shown in a list, top to bottom. */
export function listIds(page: Page, list: List): Promise<string[]> {
  return page
    .getByTestId(`${list}-list`)
    .getByTestId("mod-row")
    .evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.modId ?? ""));
}

export function button(page: Page, name: string | RegExp): Locator {
  return page.getByRole("button", { name });
}

export function issuesToggle(page: Page): Locator {
  return page.getByRole("button", { name: /errors ·/ });
}

/**
 * Drags `source` onto `target` with real pointer events, the way dnd-kit's
 * pointer sensor expects them (past its 4px activation distance, in steps).
 * `at` picks where on the target to drop: its center, or near its bottom edge.
 */
export async function dragTo(
  page: Page,
  source: Locator,
  target: Locator,
  at: "center" | "bottom" = "center",
): Promise<void> {
  const from = await source.boundingBox();
  const to = await target.boundingBox();
  if (!from || !to) throw new Error("drag source or target is not visible");
  const startX = from.x + from.width / 2;
  const startY = from.y + from.height / 2;
  const endY = at === "center" ? to.y + to.height / 2 : to.y + to.height - 10;
  await page.mouse.move(startX, startY);
  await page.mouse.down();
  await page.mouse.move(startX + 10, startY + 10, { steps: 3 });
  await page.mouse.move(to.x + to.width / 2, endY, { steps: 15 });
  await page.mouse.up();
}
