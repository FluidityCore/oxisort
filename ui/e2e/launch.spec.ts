import { copyFile, readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds, openedUrls, readSettings } from "./sandbox";
import { failToddsNext, toddsArgs, toddsFolders } from "./todds";
import { button, chooseMenuItem, modRow, settingsTab } from "./ui";

/** A harmless Windows program standing in for the game: it prints and exits. */
async function installFakeGame(app: App): Promise<void> {
  const standIn = join(process.env.SystemRoot ?? "C:/Windows", "System32", "hostname.exe");
  await copyFile(standIn, join(app.sandbox.gameDir, "RimWorldWin64.exe"));
}

test("Play starts the game", async ({ app }) => {
  await installFakeGame(app);
  await button(app.page, "Play").click();
  await expect(app.page.getByText("Game launched")).toBeVisible();
  await expect(app.page.getByRole("alertdialog")).not.toBeVisible();
});

test.describe("when the game is already running", () => {
  test.use({ runningGames: "RimWorldWin64.exe" });

  test("Play warns and Cancel leaves the game closed", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Play").click();
    const dialog = app.page.getByRole("alertdialog");
    await expect(dialog).toContainText("RimWorld is already running");
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).not.toBeVisible();
    await app.page.waitForTimeout(300);
    await expect(app.page.getByText("Game launched")).not.toBeVisible();
  });

  test("Launch anyway starts the game", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Play").click();
    await app.page.getByRole("alertdialog").getByRole("button", { name: "Launch anyway" }).click();
    await expect(app.page.getByText("Game launched")).toBeVisible();
  });
});

test("Play explains when the game executable is missing", async ({ app }) => {
  await button(app.page, "Play").click();
  await expect(app.page.getByText(/no game executable found/)).toBeVisible();
});

test("Play with unsaved changes can save them first", async ({ app }) => {
  await installFakeGame(app);
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await button(app.page, "Play").click();
  await app.page.getByRole("alertdialog").getByRole("button", { name: "Save and launch" }).click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(saved)).toEqual([...INITIAL_ACTIVE, "test.mod.oddcase"]);
});

test("Play with unsaved changes can launch without saving", async ({ app }) => {
  await installFakeGame(app);
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await button(app.page, "Play").click();
  const dialog = app.page.getByRole("alertdialog");
  await dialog.getByRole("button", { name: "Launch without saving" }).click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(saved)).toEqual(INITIAL_ACTIVE);
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
});

/** Opens Settings, sets the launch options and saves them. */
async function saveLaunchOptions(app: App, viaSteam: boolean, args: string): Promise<void> {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Game");
  const dialog = app.page.getByRole("dialog");
  await dialog.getByRole("checkbox", { name: "Launch through Steam" }).setChecked(viaSteam);
  await dialog.getByRole("textbox", { name: "Custom arguments" }).fill(args);
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect.poll(async () => (await readSettings(app.sandbox)).launch_args).toBe(args);
}

test("Play through Steam opens the Steam URL for the game", async ({ app }) => {
  await saveLaunchOptions(app, true, "");
  await button(app.page, "Play").click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  expect(await openedUrls(app.sandbox)).toEqual(["steam://rungameid/294100"]);
});

test("Play through Steam passes the custom arguments in the URL", async ({ app }) => {
  await saveLaunchOptions(app, true, '-popupwindow -savedatafolder="C:\\My Saves"');
  await button(app.page, "Play").click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  expect(await openedUrls(app.sandbox)).toEqual([
    "steam://run/294100//-popupwindow%20%22-savedatafolder%3DC%3A%5CMy%20Saves%22/",
  ]);
});

test("Play without Steam never opens a URL", async ({ app }) => {
  await installFakeGame(app);
  await button(app.page, "Play").click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  expect(await openedUrls(app.sandbox)).toEqual([]);
});

/**
 * Node standing in for the game: with `-e <code>` it runs the user's code, so
 * the custom arguments can make it record what it was started with.
 */
async function installArgsRecorder(app: App): Promise<void> {
  await copyFile(process.execPath, join(app.sandbox.gameDir, "RimWorldWin64.exe"));
}

test("Play passes the custom arguments to the game", async ({ app }) => {
  await installArgsRecorder(app);
  const record = "require('fs').writeFileSync('args.txt', JSON.stringify(process.argv.slice(1)))";
  await saveLaunchOptions(app, false, `-e "${record}" first "second word"`);
  await button(app.page, "Play").click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  const recorded = join(app.sandbox.gameDir, "args.txt");
  await expect.poll(() => readFile(recorded, "utf8").catch(() => "")).not.toBe("");
  expect(JSON.parse(await readFile(recorded, "utf8"))).toEqual(["first", "second word"]);
});

/** Node standing in for a wrapper: it records its variable and arguments, then starts the game. */
async function installWrapper(app: App): Promise<string> {
  const wrapper = join(app.sandbox.gameDir, "wrapper.exe");
  await copyFile(process.execPath, wrapper);
  return wrapper;
}

const WRAPPER_CODE =
  "const fs=require('fs');" +
  "fs.writeFileSync('wrapper.txt',JSON.stringify({v:process.env.OXI_TEST,a:process.argv.slice(1)}));" +
  "require('child_process').spawn(process.argv[1],process.argv.slice(2),{stdio:'ignore'})";
const GAME_CODE =
  "require('fs').writeFileSync('args.txt',JSON.stringify({v:process.env.OXI_TEST,a:process.argv.slice(1)}))";

test("Play runs the game through the wrapper with the variables", async ({ app }) => {
  await installArgsRecorder(app);
  const wrapper = await installWrapper(app);
  const options = `OXI_TEST=hello "${wrapper}" -e "${WRAPPER_CODE}" %command% -e "${GAME_CODE}" first`;
  await saveLaunchOptions(app, false, options);
  await button(app.page, "Play").click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  const recorded = join(app.sandbox.gameDir, "args.txt");
  await expect.poll(() => readFile(recorded, "utf8").catch(() => "")).not.toBe("");
  expect(JSON.parse(await readFile(recorded, "utf8"))).toEqual({ v: "hello", a: ["first"] });
  const wrapped = JSON.parse(await readFile(join(app.sandbox.gameDir, "wrapper.txt"), "utf8"));
  const game = join(app.sandbox.gameDir, "RimWorldWin64.exe");
  expect(wrapped.v).toBe("hello");
  expect(wrapped.a).toEqual([game, "-e", GAME_CODE, "first"]);
});

test("Play through Steam passes only the arguments after %command%", async ({ app }) => {
  await saveLaunchOptions(app, true, "OXI_TEST=1 gamemoderun %command% -popupwindow");
  await button(app.page, "Play").click();

  await expect(app.page.getByText("Game launched")).toBeVisible();
  expect(await openedUrls(app.sandbox)).toEqual(["steam://run/294100//-popupwindow/"]);
});

const BEFORE_LAUNCH = { "oxisort/todds.json": JSON.stringify({ run_before_launch: true }) };

test.describe("with todds before launch on", () => {
  test.use({ todds: true, seedFiles: BEFORE_LAUNCH });

  test("Play optimizes the active mods first and then starts the game", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Play").click();

    await expect(app.page.getByText("Game launched")).toBeVisible();
    expect(await toddsArgs(app.sandbox)).toMatch(/^-f BC1 -af BC7 -on -vf -fs -ss Textures -t -p /);
    expect(await toddsFolders(app.sandbox)).toHaveLength(INITIAL_ACTIVE.length);
    await expect(app.page.getByRole("dialog", { name: "Optimize textures" })).toBeHidden();
  });

  test("a failure says so and Cancel leaves the game closed", async ({ app }) => {
    await installFakeGame(app);
    await failToddsNext(app.sandbox);
    await button(app.page, "Play").click();

    const dialog = app.page.getByRole("alertdialog");
    await expect(dialog).toContainText("Textures couldn't be optimized");
    await expect(dialog).toContainText("todds failed");
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).toBeHidden();
    await app.page.waitForTimeout(300);
    await expect(app.page.getByText("Game launched")).toBeHidden();
  });

  test("a failure can be ignored by launching anyway", async ({ app }) => {
    await installFakeGame(app);
    await failToddsNext(app.sandbox);
    await button(app.page, "Play").click();
    await app.page.getByRole("alertdialog").getByRole("button", { name: "Launch anyway" }).click();

    await expect(app.page.getByText("Game launched")).toBeVisible();
  });
});

test.describe("with todds before launch off", () => {
  test.use({ todds: true });

  test("Play doesn't run todds", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Play").click();

    await expect(app.page.getByText("Game launched")).toBeVisible();
    await expect(toddsArgs(app.sandbox)).rejects.toThrow();
  });
});

test.describe("with todds before launch on but not installed", () => {
  test.use({ seedFiles: BEFORE_LAUNCH });

  test("Play says todds isn't installed and offers to launch anyway", async ({ app }) => {
    await installFakeGame(app);
    await button(app.page, "Play").click();

    const dialog = app.page.getByRole("alertdialog");
    await expect(dialog).toContainText("todds isn't installed");
    await dialog.getByRole("button", { name: "Launch anyway" }).click();
    await expect(app.page.getByText("Game launched")).toBeVisible();
  });
});
