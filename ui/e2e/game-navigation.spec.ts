import { copyFile, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import type { Page } from "@playwright/test";
import { expect, test, type App } from "./app";
import { button, chooseMenuItem, modRow, settingsTab } from "./ui";

async function captureThemes(page: Page, screen: string): Promise<void> {
  const dark = await page.evaluate(() => document.documentElement.classList.contains("dark"));
  for (const theme of ["light", "dark"]) {
    await page.evaluate(
      (value) => document.documentElement.classList.toggle("dark", value === "dark"),
      theme,
    );
    await page.screenshot({
      path: test.info().outputPath(`${screen}-${theme}.png`),
      animations: "disabled",
    });
  }
  await page.evaluate((value) => document.documentElement.classList.toggle("dark", value), dark);
}

async function installFakeGame(app: App): Promise<void> {
  await copyFile(
    join(process.env.SystemRoot ?? "C:/Windows", "System32", "hostname.exe"),
    join(app.sandbox.gameDir, "RimWorldWin64.exe"),
  );
}

async function startupSetting(app: App): Promise<boolean> {
  const settings = JSON.parse(await readFile(join(app.sandbox.configDir, "app.json"), "utf8")) as {
    start_on_games_screen: boolean;
  };
  return settings.start_on_games_screen;
}

async function writeImage(app: App, file: string, color = "#263e68"): Promise<Buffer> {
  const encoded = await app.page.evaluate((fill) => {
    const canvas = document.createElement("canvas");
    canvas.width = 800;
    canvas.height = 240;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = fill;
    context.fillRect(0, 0, 800, 240);
    context.fillStyle = "#b9ce95";
    context.fillRect(500, 0, 300, 240);
    return canvas.toDataURL("image/png").split(",")[1];
  }, color);
  const bytes = Buffer.from(encoded, "base64");
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, bytes);
  return bytes;
}

async function cachedArtwork(app: App): Promise<string> {
  const cache = join(app.sandbox.root, "steam-library", "appcache", "librarycache", "294100");
  await writeImage(app, join(cache, "hero-hash", "library_hero.jpg"));
  await writeImage(app, join(cache, "logo-hash", "logo.png"), "#65923c");
  return cache;
}

async function replaceCover(app: App, file: string): Promise<void> {
  const card = app.page.getByRole("article", { name: "Default", exact: true });
  const previous = await card.getByTestId("instance-cover").getAttribute("src");
  const replacement = await writeImage(app, file, "#b58c2c");
  await editDefault(app);
  await app.page.getByRole("dialog").getByRole("button", { name: "Change cover" }).click();
  await expect(app.page.getByRole("img", { name: "Cover preview" })).toBeVisible();
  await app.page.getByRole("dialog").getByRole("button", { name: "Save", exact: true }).click();
  await expect(card.getByTestId("instance-cover")).not.toHaveAttribute("src", previous ?? "");
  await expect
    .poll(() => readFile(join(app.sandbox.configDir, "rimworld", "cover.png")))
    .toEqual(replacement);
}

async function expectDecoded(page: Page, testId: string): Promise<void> {
  await expect(page.getByTestId(testId)).toBeVisible();
  await expect
    .poll(() =>
      page
        .getByTestId(testId)
        .evaluate((image) => image instanceof HTMLImageElement && image.naturalWidth > 0),
    )
    .toBe(true);
}

test("games, instances and mods connect through breadcrumbs", async ({ app }) => {
  const page = app.page;
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("button", { name: "Games", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Games", exact: true })).toBeVisible();
  await captureThemes(page, "games");
  const gameButton = page
    .getByRole("article", { name: "RimWorld", exact: true })
    .getByRole("button");
  await gameButton.focus();
  await expect(gameButton).toBeFocused();
  await gameButton.press("Enter");
  await expect(page.getByRole("heading", { name: "RimWorld instances" })).toBeVisible();
  const card = page.getByRole("article", { name: "Default", exact: true });
  await expect(card).toContainText("Active mods: 4");
  await card.getByRole("button", { name: "More actions" }).click();
  await expect(page.getByRole("menuitem", { name: "Delete…" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await page.keyboard.press("Escape");
  await editDefault(app);
  await expect(page.getByRole("textbox", { name: "Instance name" })).toBeDisabled();
  await page.getByRole("dialog").getByRole("button", { name: "Save", exact: true }).click();
  await captureThemes(page, "instances");
  await button(page, "List").click();
  await card.getByRole("button", { name: "Open", exact: true }).press("Enter");
  await expect(page.getByTestId("active-list")).toBeVisible();
  await navigation.getByRole("button", { name: "RimWorld", exact: true }).click();
  await expect(button(page, "List")).toHaveAttribute("aria-pressed", "true");
  await captureThemes(page, "instances-list");
  await navigation.getByRole("button", { name: "Games", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Games", exact: true })).toBeVisible();
});

test("leaving mods through either breadcrumb guards unsaved changes", async ({ app }) => {
  const page = app.page;
  await modRow(page, "inactive", "test.mod.oddcase").dblclick();
  for (const name of ["RimWorld", "Games"]) {
    await page.getByRole("navigation").getByRole("button", { name, exact: true }).click();
    const dialog = page.getByRole("alertdialog");
    await expect(dialog).toContainText("Discard unsaved changes?");
    await dialog.getByRole("button", { name: "Keep editing", exact: true }).click();
    await expect(page.getByTestId("active-list")).toBeVisible();
  }
  await page.getByRole("navigation").getByRole("button", { name: "RimWorld", exact: true }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Discard changes" }).click();
  await expect(page.getByRole("heading", { name: "RimWorld instances" })).toBeVisible();
});

test("startup setting persists and opens the games screen on reload", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Application");
  const checkbox = app.page.getByRole("checkbox", { name: "Start on the games screen" });
  await checkbox.click();
  await expect(checkbox).toBeChecked();
  await expect.poll(() => startupSetting(app)).toBe(true);
  await app.page.reload();
  await expect(app.page.getByRole("heading", { name: "Games", exact: true })).toBeVisible();
  await app.page.getByRole("banner").getByRole("button", { name: "Settings", exact: true }).click();
  await settingsTab(app.page, "Application");
  await expect(checkbox).toBeChecked();
  await checkbox.click();
  await expect(checkbox).not.toBeChecked();
  await expect.poll(() => startupSetting(app)).toBe(false);
  await app.page.reload();
  await expect(button(app.page, /^Instance$/)).toContainText("Default");
});

test.describe("starting in the library", () => {
  test.use({ appSettings: { start_on_games_screen: true } });

  test("local Steam artwork renders and missing artwork uses the generic icon", async ({ app }) => {
    const card = app.page.getByRole("article", { name: "RimWorld", exact: true });
    await expect(card.getByTestId("game-placeholder")).toBeVisible();
    await expect(card.getByTestId("game-hero")).toHaveCount(0);
    const cache = await cachedArtwork(app);
    await app.page.reload();
    await expectDecoded(app.page, "game-hero");
    await expect(card.getByRole("img", { name: "RimWorld", exact: true })).toBeVisible();
    await expect(card.getByTestId("game-placeholder")).toHaveCount(0);
    await captureThemes(app.page, "games-artwork");
    await card.getByRole("button", { name: "RimWorld", exact: true }).click();
    await expectDecoded(app.page, "instance-cover");
    await expect(app.page.getByTestId("instance-cover")).toHaveAttribute("data-source", "game");
    await rm(cache, { recursive: true });
    await app.page.reload();
    await expect(card.getByTestId("game-placeholder")).toBeVisible();
    await expect(card.getByTestId("game-hero")).toHaveCount(0);
  });

  test("Play opens and scans an instance before launching it", async ({ app }) => {
    await installFakeGame(app);
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    await app.page
      .getByRole("article", { name: "Default", exact: true })
      .getByRole("button", { name: "Play", exact: true })
      .click();
    await expect(app.page.getByTestId("active-list")).toBeVisible();
    await expect(app.page.getByText("Game launched", { exact: true })).toBeVisible();
  });

  test("layout storage failure still allows browsing", async ({ app }) => {
    await app.page.evaluate(() => {
      Storage.prototype.setItem = () => {
        throw new Error("unavailable");
      };
    });
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    await button(app.page, "List").click();
    await expect(button(app.page, "List")).toHaveAttribute("aria-pressed", "true");
  });
});

test.describe("instance cover images", () => {
  test.use({ appSettings: { start_on_games_screen: true }, dialogFile: "selected-cover.png" });

  test("uploading, replacing and removing a cover refreshes cards and list thumbnails", async ({
    app,
  }) => {
    await cachedArtwork(app);
    const selected = join(app.sandbox.root, "selected-cover.png");
    const image = await writeImage(app, selected, "#89395e");
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    const card = app.page.getByRole("article", { name: "Default", exact: true });
    await editDefault(app);
    await expect(
      app.page.getByRole("dialog").getByRole("button", { name: "Remove cover" }),
    ).toBeDisabled();
    await app.page.getByRole("dialog").getByRole("button", { name: "Change cover" }).click();
    await expect(app.page.getByRole("img", { name: "Cover preview" })).toBeVisible();
    await app.page.getByRole("dialog").getByRole("button", { name: "Save", exact: true }).click();
    await expect(card.getByTestId("instance-cover")).toHaveAttribute("data-source", "instance");
    const saved = join(app.sandbox.configDir, "rimworld", "cover.png");
    expect(await readFile(saved)).toEqual(image);
    await expectDecoded(app.page, "instance-cover");
    await replaceCover(app, selected);
    await button(app.page, "List").click();
    await expectDecoded(app.page, "instance-cover");
    await captureThemes(app.page, "instance-cover-list");
    await editDefault(app);
    await app.page.getByRole("dialog").getByRole("button", { name: "Remove cover" }).click();
    await expect(app.page.getByRole("img", { name: "Cover preview" })).toHaveCount(0);
    await app.page.getByRole("dialog").getByRole("button", { name: "Save", exact: true }).click();
    await expect(card.getByTestId("instance-cover")).toHaveAttribute("data-source", "game");
    await expect
      .poll(() =>
        readFile(saved).then(
          () => true,
          () => false,
        ),
      )
      .toBe(false);
  });
});

test("an undetected game without a saved selection starts in games and can be configured", async ({
  app,
}) => {
  await writeFile(
    join(app.sandbox.configDir, "rimworld", "settings.json"),
    JSON.stringify({ game_dir: join(app.sandbox.root, "missing") }),
  );
  await writeFile(join(app.sandbox.configDir, "app.json"), JSON.stringify({ language: "en" }));
  await app.page.reload();
  const card = app.page.getByRole("article", { name: "RimWorld", exact: true });
  await expect(card).toContainText("Not detected");
  await card.getByRole("button", { name: "Set game folder" }).click();
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Game folder", exact: true }).fill(app.sandbox.gameDir);
  await dialog.getByRole("button", { name: "Save folder", exact: true }).click();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(card).toContainText("Detected");
});

test.describe("running game confirmation from the library", () => {
  test.use({ appSettings: { start_on_games_screen: true }, runningGames: "RimWorldWin64.exe" });
  test("Play preserves the running game dialog", async ({ app }) => {
    await installFakeGame(app);
    await app.page
      .getByRole("article", { name: "RimWorld", exact: true })
      .getByRole("button")
      .click();
    await app.page
      .getByRole("article", { name: "Default", exact: true })
      .getByRole("button", { name: "Play", exact: true })
      .click();
    const dialog = app.page.getByRole("alertdialog");
    await expect(dialog).toContainText("RimWorld is already running");
    await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
    await expect(app.page.getByText("Game launched", { exact: true })).toHaveCount(0);
  });
});

async function editDefault(app: App): Promise<void> {
  await app.page
    .getByRole("article", { name: "Default", exact: true })
    .getByRole("button", { name: "More actions" })
    .click();
  await app.page.getByRole("menuitem", { name: "Edit…", exact: true }).click();
}
