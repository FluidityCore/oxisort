import { once } from "node:events";

import { expect, test, type App } from "./app";
import { button, modRow } from "./ui";

async function makeChange(app: App) {
  await modRow(app.page, "inactive", "test.mod.oddcase").dblclick();
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
}

function discardDialog(app: App) {
  return app.page.getByRole("alertdialog", { name: "Discard unsaved changes?" });
}

test("Save shows a dot only while the active list differs from the game's", async ({ app }) => {
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
  await makeChange(app);
  await modRow(app.page, "active", "test.mod.oddcase").dblclick();
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("Rescan asks before discarding changes", async ({ app }) => {
  await makeChange(app);
  await button(app.page, "Rescan").click();
  await discardDialog(app).getByRole("button", { name: "Keep editing" }).click();
  await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();

  await button(app.page, "Rescan").click();
  await discardDialog(app).getByRole("button", { name: "Discard changes" }).click();
  await expect(modRow(app.page, "inactive", "test.mod.oddcase")).toBeVisible();
});

test("closing the window asks before discarding changes", async ({ app }) => {
  await makeChange(app);
  app.requestClose();
  await discardDialog(app).getByRole("button", { name: "Keep editing" }).click();
  await expect(modRow(app.page, "active", "test.mod.oddcase")).toBeVisible();
  expect(app.process.exitCode).toBeNull();

  const exited = once(app.process, "exit");
  app.requestClose();
  // The window can close before Playwright hears back from the click; the exit is the check.
  await discardDialog(app)
    .getByRole("button", { name: "Discard changes" })
    .click()
    .catch(() => undefined);
  await exited;
});

test("closing without changes doesn't ask", async ({ app }) => {
  const exited = once(app.process, "exit");
  app.requestClose();
  await exited;
});
