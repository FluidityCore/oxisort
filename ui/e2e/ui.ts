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

/** A menu of the menu bar, by its exact name. */
export function menuBarItem(page: Page, menu: string): Locator {
  return page.getByRole("menubar").getByRole("menuitem", { name: menu, exact: true });
}

/** The popup of a menu bar menu, or of a submenu (named after the item that opens it). */
function menuPopup(page: Page, name: string): Locator {
  return page.getByRole("menu", { name, exact: true });
}

/** A menu item or checkable menu item, matched by its exact name unless given a pattern. */
function itemIn(popup: Locator, name: string | RegExp): Locator {
  const options = typeof name === "string" ? { name, exact: true } : { name };
  return popup.getByRole("menuitem", options).or(popup.getByRole("menuitemcheckbox", options));
}

/**
 * Opens a menu of the menu bar, then each submenu along `path` but the last
 * item, and returns that item without choosing it: `menuItem(page, "File",
 * "Folders", "Logs")`. Use it to look at an item; `chooseMenuItem` picks one.
 */
export async function menuItem(
  page: Page,
  menu: string,
  ...path: [string | RegExp, ...Array<string | RegExp>]
): Promise<Locator> {
  // Opening a menu while another is still open would just switch to it.
  await expect(page.getByRole("menu")).toHaveCount(0);
  await menuBarItem(page, menu).click();
  let popup = menuPopup(page, menu);
  await expect(popup).toBeVisible();
  for (const name of path.slice(0, -1)) {
    await itemIn(popup, name).click();
    popup = menuPopup(page, String(name));
    await expect(popup).toBeVisible();
  }
  return itemIn(popup, path[path.length - 1]);
}

/** Opens a menu (and its submenus) and chooses the last item of `path`. */
export async function chooseMenuItem(
  page: Page,
  menu: string,
  ...path: [string | RegExp, ...Array<string | RegExp>]
): Promise<void> {
  await (await menuItem(page, menu, ...path)).click();
}

/**
 * The Settings dialog; its accessible name is the page it shows, so it is found by its sidebar,
 * the only navigation in a dialog, which works in every language.
 */
export function settingsDialog(page: Page): Locator {
  return page.getByRole("dialog").filter({ has: page.getByRole("navigation") });
}

const GAME_PAGES = ["Folders", "Game", "Sorting", "Databases"];

/**
 * Opens a page of the open Settings dialog from its sidebar, by its exact name.
 * The pages are Appearance and Application (General); SteamCMD and
 * Textures (Tools); and Folders, Game, Sorting and Databases,
 * which the sidebar lists under each game, so those are `game`'s.
 */
export async function settingsTab(page: Page, name: string, game = "RimWorld"): Promise<void> {
  const nav = settingsDialog(page).getByRole("navigation");
  const group = nav
    .locator(":scope > div")
    .filter({ has: page.getByRole("heading", { name: game, exact: true }) });
  const scope = GAME_PAGES.includes(name) ? group : nav;
  await scope.getByRole("button", { name, exact: true }).click();
}

/** Picks an option of a shadcn select (a combobox button with a listbox), by its exact text. */
export async function chooseOption(select: Locator, option: string): Promise<void> {
  await select.click();
  await select.page().getByRole("option", { name: option, exact: true }).click();
}

/** Switches to the Log tab and waits for the log view. */
export async function openLogTab(page: Page): Promise<void> {
  await page.getByRole("tab", { name: "Log", exact: true }).click();
  await expect(page.getByTestId("log-view")).toBeVisible();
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
