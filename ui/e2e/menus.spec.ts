import { readFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { expect, test, type App } from "./app";
import { REPO_ROOT } from "./paths";
import { chooseMenuItem, menuBarItem, menuItem } from "./ui";

/** The app's version: the workspace's, which the Tauri build uses. */
function appVersion(): string {
  const cargo = readFileSync(join(REPO_ROOT, "Cargo.toml"), "utf8");
  return /^\[workspace\.package\][^[]*?^version = "([^"]+)"/m.exec(cargo)?.[1] ?? "unknown";
}

const MENUS: Array<{ menu: string; items: Array<string | RegExp> }> = [
  {
    menu: "File",
    items: [
      "Open list…",
      "Import from a save…",
      "Append from file…",
      "Export list…",
      "Import from link…",
      "Share on Rentry",
      "Share list (with tags)",
      "Copy list to clipboard",
      "History…",
      "Export mods as JSON…",
      "Export mods as Markdown…",
      "Import notes from JSON…",
      "Folders",
      "Settings…",
    ],
  },
  {
    menu: "Mods",
    items: [
      "Add mod",
      "Replacements",
      "GitHub mods…",
      "Check for mod updates",
      "Update all mods",
      "Activate dependencies",
      "Test the list…",
      /^Duplicate mods…/,
      /^Unreadable mods…/,
      "Clear active list…",
      "Restore list…",
    ],
  },
  { menu: "Rules", items: ["My rules", /^Update community rules/] },
  {
    menu: "Workshop",
    items: [
      "Browse Workshop",
      "Export as Steam collection",
      /^Download list \(\d+\)$/,
      "Workshop items…",
      "SteamCMD",
    ],
  },
  { menu: "Tools", items: ["Textures", "Search in files…", "View log", "Troubleshooting"] },
  { menu: "Help", items: ["Check for Oxisort updates", "About Oxisort…"] },
];

for (const { menu, items } of MENUS) {
  test(`the ${menu} menu opens and lists its items`, async ({ app }) => {
    await menuBarItem(app.page, menu).click();
    const popup = app.page.getByRole("menu", { name: menu, exact: true });
    await expect(popup).toBeVisible();
    for (const name of items) {
      const options = typeof name === "string" ? { name, exact: true } : { name };
      await expect(
        popup.getByRole("menuitem", options).or(popup.getByRole("menuitemcheckbox", options)),
      ).toBeVisible();
    }
    await expect(popup.locator('[role^="menuitem"]')).toHaveCount(items.length);
    await app.page.keyboard.press("Escape");
    await expect(popup).toBeHidden();
  });
}

test("the submenus list their items", async ({ app }) => {
  const { page } = app;
  const submenus: Array<[string[], string[]]> = [
    [
      ["Mods", "Add mod"],
      ["Zip file", "Zip URL", "Git repository", "GitHub release"],
    ],
    [
      ["Tools", "Textures"],
      ["Optimize active mods", "Optimize all mods", "Delete optimized textures of active mods…"],
    ],
    [["Workshop", "SteamCMD"], ["Install SteamCMD"]],
  ];
  for (const [[menu, submenu], items] of submenus) {
    await menuItem(page, menu, submenu, items[0]);
    const popup = page.getByRole("menu", { name: submenu, exact: true });
    for (const name of items) {
      await expect(popup.getByRole("menuitem", { name, exact: true })).toBeVisible();
    }
    await expect(popup.getByRole("menuitem")).toHaveCount(items.length);
    await page.keyboard.press("Escape");
    await expect(popup).toBeHidden();
  }
});

test("the arrow keys move between the menus", async ({ app }) => {
  const { page } = app;
  const file = menuBarItem(page, "File");
  await file.focus();
  await file.press("ArrowDown");
  const popup = page.getByRole("menu", { name: "File", exact: true });
  await expect(popup.getByRole("menuitem", { name: "Open list…" })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("menu", { name: "Mods", exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(menuBarItem(page, "Mods")).toBeFocused();
});

test("the View log item opens the Log tab and the Mods tab comes back", async ({ app }) => {
  const { page } = app;
  const tab = (name: string) => page.getByRole("tab", { name, exact: true });
  await expect(tab("Mods")).toHaveAttribute("aria-selected", "true");

  await chooseMenuItem(page, "Tools", "View log");
  await expect(page.getByTestId("log-view")).toBeVisible();
  await expect(tab("Log")).toHaveAttribute("aria-selected", "true");

  await tab("Mods").click();
  await expect(page.getByTestId("log-view")).toHaveCount(0);
  await expect(tab("Mods")).toHaveAttribute("aria-selected", "true");
});

test("My rules opens the rules editor", async ({ app }) => {
  await chooseMenuItem(app.page, "Rules", "My rules");
  await expect(app.page.getByRole("dialog", { name: "Rules" })).toBeVisible();
});

test("the Rules menu says how fresh the community rules are", async ({ app }) => {
  const update = await menuItem(app.page, "Rules", /^Update community rules/);
  await expect(update).toContainText("Community rules not downloaded yet.");
});

test("About shows the version and the license", async ({ app }) => {
  await chooseMenuItem(app.page, "Help", "About Oxisort…");
  const dialog = app.page.getByRole("dialog", { name: "About Oxisort" });
  await expect(dialog).toContainText(`Version ${appVersion()}`);
  await expect(dialog).toContainText("GPL-3.0");
});

test.describe("with SteamCMD installed", () => {
  test.use({ steamCmd: { items: [] } });

  test("the SteamCMD menu offers to reinstall it and to clear its cache", async ({ app }) => {
    await menuItem(app.page, "Workshop", "SteamCMD", "Reinstall SteamCMD");
    const popup = app.page.getByRole("menu", { name: "SteamCMD", exact: true });
    await expect(popup.getByRole("menuitem", { name: "Reinstall SteamCMD" })).toBeVisible();
    await expect(popup.getByRole("menuitem", { name: "Clear cache" })).toBeVisible();
  });
});

/** How far the top bar's content runs past its own width. */
function overflowOf(page: Page): Promise<number> {
  return page.getByRole("banner").evaluate((header) => header.scrollWidth - header.clientWidth);
}

async function expectFits(app: App, width: number) {
  const { page } = app;
  await page.setViewportSize({ width, height: 700 });
  const names = ["File", "Mods", "Rules", "Workshop", "Tools", "Help"];
  const controls = [
    ...names.map((name) => menuBarItem(page, name)),
    ...["Rescan", "Sort", "Save", "Play"].map((name) =>
      page.getByRole("banner").getByRole("button", { name: new RegExp(`^${name}`) }),
    ),
  ];
  for (const control of controls) {
    await expect(control).toBeVisible();
    const box = await control.boundingBox();
    expect(box).not.toBeNull();
    expect((box?.x ?? 0) + (box?.width ?? 0)).toBeLessThanOrEqual(width);
  }
  const overflow = await overflowOf(page);
  expect(overflow).toBeLessThanOrEqual(0);
}

/** The game summary (version and folder) must not run under the daily actions. */
async function expectSummaryClear(app: App) {
  const { page } = app;
  const summary = page.getByRole("banner").getByText(app.sandbox.gameDir);
  const rescan = page
    .getByRole("banner")
    .getByRole("button", { name: /^(Rescan|Volver a escanear)/ });
  const [s, r] = [await summary.boundingBox(), await rescan.boundingBox()];
  expect(s).not.toBeNull();
  expect(r).not.toBeNull();
  const sameRow = Math.abs((s?.y ?? 0) - (r?.y ?? 0)) < (r?.height ?? 0);
  if (sameRow) expect((s?.x ?? 0) + (s?.width ?? 0)).toBeLessThanOrEqual(r?.x ?? 0);
}

test("the game folder is cut to fit and shown in full on hover", async ({ app }) => {
  const { page } = app;
  await page.setViewportSize({ width: 800, height: 700 });
  await expectSummaryClear(app);
  await page.getByRole("banner").getByText(app.sandbox.gameDir).hover();
  await expect(page.getByRole("tooltip")).toContainText(app.sandbox.gameDir);
});

test("the bar fits at 1280 px", async ({ app }) => {
  await expectFits(app, 1280);
});

test("the bar stays usable at the 800 px minimum width", async ({ app }) => {
  await expectFits(app, 800);
});

test.describe("in Spanish, whose labels are the longest", () => {
  test.use({ appSettings: { language: "es" } });

  test("the bar stays usable at the 800 px minimum width", async ({ app }) => {
    const { page } = app;
    await page.setViewportSize({ width: 800, height: 700 });
    for (const name of ["Archivo", "Mods", "Reglas", "Workshop", "Herramientas", "Ayuda"]) {
      const box = await menuBarItem(page, name).boundingBox();
      expect((box?.x ?? 0) + (box?.width ?? 0)).toBeLessThanOrEqual(800);
    }
    const overflow = await overflowOf(page);
    expect(overflow).toBeLessThanOrEqual(0);
    await expectSummaryClear(app);
  });
});
