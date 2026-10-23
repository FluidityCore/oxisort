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
