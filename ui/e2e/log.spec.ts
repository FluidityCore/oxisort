import { appendFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { button, chooseMenuItem } from "./ui";

function logLines(app: App) {
  return app.page.getByTestId("log-line");
}

async function openLog(app: App) {
  await chooseMenuItem(app.page, "Tools", "Log");
  await expect(app.page.getByTestId("log-view")).toBeVisible();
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

test("Errors only hides everything but the errors", async ({ app }) => {
  await openLog(app);
  await expect(logLines(app)).toHaveCount(6);
  await button(app.page, "Errors only").click();
  await expect(logLines(app)).toHaveCount(1);
  await expect(logLines(app).first()).toContainText("NullReferenceException");
  await button(app.page, "Errors only").click();
  await expect(logLines(app)).toHaveCount(6);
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
  await button(app.page, "Refresh").click();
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
  await button(app.page, "Errors only").click();
  await expect(logLines(app).filter({ hasText: "the last thing that went wrong" })).toBeVisible();
  await expect(button(app.page, "Refresh")).toBeEnabled();
});

test("without log files the view says so", async ({ app }) => {
  await rm(join(app.sandbox.logDir, "Player.log"));
  await rm(join(app.sandbox.logDir, "Player-prev.log"));
  await openLog(app);
  await expect(app.page.getByText(/No log files found/)).toBeVisible();
});
