import { appendFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { decryptPaste, PASTE_ID } from "./privatebin-server";
import { PLAYER_LOG, WORKSHOP_UPDATED, openedUrls, setWorkshopUpdated } from "./sandbox";
import { button, modRow, openLogTab } from "./ui";

function logLines(app: App) {
  return app.page.getByTestId("log-line");
}

async function openLog(app: App) {
  await openLogTab(app.page);
}

/** Chooses an item of the log's "More actions" menu. */
async function chooseLogAction(app: App, name: string) {
  await button(app.page, "More actions").click();
  await app.page.getByRole("menuitem", { name }).click();
}

test("the log view shows the newest log with errors and warnings highlighted", async ({ app }) => {
  await openLog(app);
  await expect(app.page.getByLabel("Log file")).toHaveValue("Player.log");
  const error = logLines(app).filter({ hasText: "NullReferenceException" });
  await expect(error).toHaveAttribute("data-level", "error");
  await expect(logLines(app).filter({ hasText: "Warning: texture" })).toHaveAttribute(
    "data-level",
    "warning",
  );
  await expect(logLines(app).filter({ hasText: "Done loading" })).not.toHaveAttribute("data-level");
});

/** Picks a kind of line in the sidebar's "Show" list (each choice also carries its count). */
function filterBy(app: App, kind: string) {
  return app.page
    .getByRole("radiogroup", { name: "Show" })
    .getByRole("radio", { name: new RegExp(`^${kind}`) })
    .click();
}

test("the filter shows only one kind of line", async ({ app }) => {
  await openLog(app);
  // The exception's stack trace is folded under it until it is opened.
  await expect(logLines(app)).toHaveCount(5);
  const trace = button(app.page, "1 lines");
  await trace.click();
  await expect(logLines(app)).toHaveCount(6);
  await trace.click();
  await expect(logLines(app)).toHaveCount(5);
  await filterBy(app, "Errors");
  await expect(logLines(app)).toHaveCount(1);
  await expect(logLines(app).first()).toContainText("NullReferenceException");
  await filterBy(app, "Warnings");
  await expect(logLines(app)).toHaveCount(1);
  await expect(logLines(app).first()).toContainText("Warning: texture");
  await filterBy(app, "Info");
  await expect(logLines(app)).toHaveCount(3);
  await filterBy(app, "All lines");
  await expect(logLines(app)).toHaveCount(5);
});

const GAME_LOG = [
  "Loading mod Test Mod A",
  "Error: first failure in Test Mod A",
  "Key binding conflict: Jump and Crouch",
  "Could not resolve cross-reference to Other Mod",
  "NullReferenceException in Other Mod",
  "Error: last failure",
].join("\n");

async function openGameLog(app: App) {
  await writeFile(join(app.sandbox.logDir, "Player.log"), GAME_LOG, "utf8");
  await openLog(app);
  await expect(logLines(app)).toHaveCount(6);
}

async function openRecentlyUpdatedErrorLog(app: App) {
  await setWorkshopUpdated(app.sandbox, {
    ...WORKSHOP_UPDATED,
    "1000000001": Math.floor(Date.now() / 1000) - 2 * 24 * 60 * 60,
  });
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(
    modRow(app.page, "active", "test.mod.workshop").getByTestId("recent-mark"),
  ).toBeVisible();
  await writeFile(
    join(app.sandbox.logDir, "Player.log"),
    [
      "Error: test.mod.a failed",
      "Error: test.mod.a failed again",
      "Error: test.mod.workshop failed",
    ].join("\n"),
    "utf8",
  );
  await openLog(app);
}

test("a recently updated erroring mod is highlighted first and opens its changelog", async ({
  app,
}) => {
  await openRecentlyUpdatedErrorLog(app);
  const first = app.page.getByTestId("log-mod-error").first();
  await expect(first).toHaveAttribute("data-suspect", "true");
  await expect(first).toContainText("Suspect");
  await expect(first).toContainText("Updated 2 days ago");
  await first.getByRole("button", { name: "Open changelog", exact: true }).click();
  await expect
    .poll(() => openedUrls(app.sandbox))
    .toEqual(["https://steamcommunity.com/sharedfiles/filedetails/changelog/1000000001"]);
  await expect(
    first.getByRole("button", { name: "Open Workshop page", exact: true }),
  ).toBeVisible();
  await first.getByRole("button", { name: "Go to mod", exact: true }).click();
  await expect(app.page.getByTestId("log-view")).toBeHidden();
  await expect(modRow(app.page, "active", "test.mod.workshop")).toHaveAttribute(
    "data-selected",
    "true",
  );
});

test("without recently updated erroring mods the analysis adds no update indicators", async ({
  app,
}) => {
  await openGameLog(app);
  await expect(app.page.getByTestId("log-mod-error")).not.toHaveCount(0);
  await expect(app.page.locator('[data-testid="log-mod-error"][data-suspect]')).toHaveCount(0);
  await expect(app.page.getByRole("button", { name: "Open changelog", exact: true })).toHaveCount(
    0,
  );
});

test("the game's key binding conflicts and mod problems can be singled out", async ({ app }) => {
  await openGameLog(app);
  await filterBy(app, "Key binding conflicts");
  await expect(logLines(app)).toHaveCount(1);
  await expect(logLines(app).first()).toContainText("Jump and Crouch");
  await filterBy(app, "Mod problems");
  await expect(logLines(app).filter({ hasText: "Could not resolve" })).toBeVisible();
  await filterBy(app, "Exceptions");
  await expect(logLines(app)).toHaveCount(1);
});

test("the statistics count the lines of each kind", async ({ app }) => {
  await openGameLog(app);
  const stat = (kind: string) => app.page.getByTestId(`log-stat-${kind}`).locator("span").last();
  await expect(stat("error")).toHaveText("3");
  await expect(stat("exception")).toHaveText("1");
  await expect(stat("warning")).toHaveText("0");
  await expect(stat("info")).toHaveText("3");
  await expect(stat("keyConflict")).toHaveText("1");
  await expect(stat("modProblem")).toHaveText("1");
});

test("the log can be searched and narrowed to one mod", async ({ app }) => {
  await openGameLog(app);
  await app.page.getByLabel("Search the log").fill("FAILURE");
  await expect(logLines(app)).toHaveCount(2);
  await app.page.getByLabel("Mod", { exact: true }).selectOption({ label: "Test Mod A" });
  await expect(logLines(app)).toHaveCount(1);
  await expect(logLines(app).first()).toContainText("first failure");
  await app.page.getByLabel("Search the log").fill("");
  await expect(logLines(app)).toHaveCount(2);
  await app.page.getByLabel("Mod", { exact: true }).selectOption({ label: "All mods" });
  await expect(logLines(app)).toHaveCount(6);
});

test("the next and previous error buttons walk the errors, going round", async ({ app }) => {
  await openGameLog(app);
  const current = app.page.locator('[data-testid="log-line"][data-current]');
  await button(app.page, "Next error").click();
  await expect(current).toContainText("first failure");
  await button(app.page, "Next error").click();
  await expect(current).toContainText("NullReferenceException");
  await button(app.page, "Next error").click();
  await expect(current).toContainText("last failure");
  await button(app.page, "Next error").click();
  await expect(current).toContainText("first failure");
  await button(app.page, "Previous error").click();
  await expect(current).toContainText("last failure");
});

test("live mode shows the lines the game writes without reading the log again", async ({ app }) => {
  await writeFile(join(app.sandbox.logDir, "Player.log"), `${PLAYER_LOG}\n`, "utf8");
  await openLog(app);
  await button(app.page, "Live").click();
  await expect(button(app.page, "Live")).toHaveAttribute("aria-pressed", "true");
  await appendFile(join(app.sandbox.logDir, "Player.log"), "Error: written while live\n", "utf8");
  const live = logLines(app).filter({ hasText: "written while live" });
  await expect(live).toHaveAttribute("data-level", "error");
  await expect(app.page.getByTestId("log-stat-error").locator("span").last()).toHaveText("2");
  await appendFile(join(app.sandbox.logDir, "Player.log"), "Warning: and another\n", "utf8");
  await expect(logLines(app).filter({ hasText: "and another" })).toBeVisible();
  await expect(logLines(app)).toHaveCount(7);
});

test.describe("uploading the log", () => {
  test.use({ privateBin: true });

  test("asks first and sends nothing when cancelled", async ({ app }) => {
    await openLog(app);
    await chooseLogAction(app, "Upload log");
    const confirm = app.page.getByTestId("log-upload-confirm");
    await expect(confirm).toContainText("third-party service");
    await confirm.getByRole("button", { name: "Cancel" }).click();
    await expect(confirm).toBeHidden();
    expect(app.privateBinServer?.uploads).toHaveLength(0);
  });

  test("sends the log encrypted and shows a link that opens it", async ({ app }) => {
    await openLog(app);
    await chooseLogAction(app, "Upload log");
    await app.page
      .getByTestId("log-upload-confirm")
      .getByRole("button", { name: "Upload" })
      .click();
    const link = await app.page.getByTestId("log-upload-url").textContent();
    const server = app.privateBinServer;
    expect(link).toMatch(new RegExp(`^${server?.url}/\\?${PASTE_ID}#[1-9A-HJ-NP-Za-km-z]+$`));
    const uploads = server?.uploads ?? [];
    expect(uploads).toHaveLength(1);
    const [page, key = ""] = (link ?? "").split("#");
    expect(page).toBe(`${server?.url}/?${PASTE_ID}`);
    expect(uploads[0]?.body).not.toContain("NullReferenceException");
    expect(uploads[0]?.body).not.toContain(key);
    expect(decryptPaste(uploads[0]?.body ?? "", key)).toBe(PLAYER_LOG);
  });

  test("a failed upload says so and shows no link", async ({ app }) => {
    await app.privateBinServer?.close();
    await openLog(app);
    await chooseLogAction(app, "Upload log");
    await app.page
      .getByTestId("log-upload-confirm")
      .getByRole("button", { name: "Upload" })
      .click();
    await expect(app.page.getByTestId("log-upload-url")).toHaveCount(0);
  });
});

test("another log file can be picked", async ({ app }) => {
  await openLog(app);
  await app.page.getByLabel("Log file").selectOption("Player-prev.log");
  await expect(logLines(app).filter({ hasText: "Previous session" })).toBeVisible();
  await expect(logLines(app).filter({ hasText: "NullReferenceException" })).toHaveCount(0);
});

test("Refresh reads the lines the game wrote since", async ({ app }) => {
  await openLog(app);
  await appendFile(join(app.sandbox.logDir, "Player.log"), "\nError: a new failure", "utf8");
  await chooseLogAction(app, "Refresh");
  await expect(logLines(app).filter({ hasText: "a new failure" })).toHaveAttribute(
    "data-level",
    "error",
  );
});

test("a large log opens showing only its end", async ({ app }) => {
  const line = "Loading something that takes a while to write down in the log, line";
  const big = Array.from({ length: 120_000 }, (_, index) => `${line} ${index}`);
  big.push("Error: the last thing that went wrong");
  await writeFile(join(app.sandbox.logDir, "Player.log"), big.join("\n"), "utf8");
  await openLog(app);
  await expect(app.page.getByText(/Showing the end of a .* MB log/)).toBeVisible();
  await filterBy(app, "Errors");
  await expect(logLines(app).filter({ hasText: "the last thing that went wrong" })).toBeVisible();
  await button(app.page, "More actions").click();
  await expect(app.page.getByRole("menuitem", { name: "Refresh" })).toBeEnabled();
});

test("without log files the view says so", async ({ app }) => {
  await rm(join(app.sandbox.logDir, "Player.log"));
  await rm(join(app.sandbox.logDir, "Player-prev.log"));
  await openLog(app);
  await expect(app.page.getByText(/No log files found/)).toBeVisible();
});
