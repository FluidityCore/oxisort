import { expect, type Locator, type Page } from "@playwright/test";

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

/** The divider row with this name in the active list. */
export function dividerRow(page: Page, name: string): Locator {
  return page.getByTestId("active-list").getByTestId("divider-row").filter({ hasText: name });
}

/** The active list's rows, top to bottom: mod ids, and `divider:<name>` for dividers. */
export function activeRows(page: Page): Promise<string[]> {
  return page
    .getByTestId("active-list")
    .locator('[data-testid="mod-row"], [data-testid="divider-row"]')
    .evaluateAll((rows) =>
      rows.map((row) => {
        const element = row as HTMLElement;
        return element.dataset.modId ?? `divider:${element.textContent?.trim()}`;
      }),
    );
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
  const from = await box(source);
  const startX = from.x + from.width / 2;
  const startY = from.y + from.height / 2;
  await page.mouse.move(startX, startY);
  await page.mouse.down();
  await page.mouse.move(startX + 10, startY + 10, { steps: 3 });
  // The dragged row fades once dnd-kit has activated the drag.
  await expect(source).toHaveCSS("opacity", "0.6");
  // Measured only now: starting the drag can shift the other rows.
  const to = await box(target);
  const endX = to.x + to.width / 2;
  const endY = at === "center" ? to.y + to.height / 2 : to.y + to.height - 10;
  await page.mouse.move(endX, endY, { steps: 15 });
  // dnd-kit commits the drop target a render later; release only once a
  // droppable inside the target reports it.
  await page.mouse.move(endX, endY + 1);
  // A list with rows can also resolve the drop to its last row, so accept any.
  if (at === "center") await expect(target).toHaveAttribute("data-over", "true");
  else await expect(target.locator('[data-over="true"]').first()).toBeAttached();
  await page.mouse.up();
}

async function box(
  locator: Locator,
): Promise<{ x: number; y: number; width: number; height: number }> {
  const rect = await locator.boundingBox();
  if (!rect) throw new Error("drag source or target is not visible");
  return rect;
}
