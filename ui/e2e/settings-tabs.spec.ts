import { expect, test } from "./app";
import { chooseMenuItem, settingsTab } from "./ui";

const TABS = ["Folders", "Game", "Sorting", "Tools", "App"];

test("the settings are grouped in tabs and each one shows only its own sections", async ({
  app,
}) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  await expect(dialog.getByRole("tab")).toHaveText(TABS);
  await expect(dialog.getByRole("tab", { name: "Folders" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(dialog.getByRole("textbox", { name: "Game folder" })).toBeVisible();
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).toHaveCount(0);

  await settingsTab(app.page, "Game");
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).toBeVisible();
  await expect(dialog.getByRole("textbox", { name: "Game folder" })).toHaveCount(0);

  await settingsTab(app.page, "Tools");
  await expect(dialog.getByRole("heading", { name: "Texture optimization (todds)" })).toBeVisible();
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).toHaveCount(0);

  await settingsTab(app.page, "App");
  await expect(dialog.getByRole("heading", { name: "Appearance" })).toBeVisible();
  await expect(dialog.getByRole("combobox", { name: "Language" })).toBeVisible();
});

test("an edit in a tab is still there after visiting the others", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  await settingsTab(app.page, "Game");
  await dialog.getByRole("textbox", { name: "Custom arguments" }).fill("-nolog");

  for (const tab of ["Sorting", "Tools", "Folders", "Game"]) await settingsTab(app.page, tab);

  await expect(dialog.getByRole("textbox", { name: "Custom arguments" })).toHaveValue("-nolog");
});

test("the dialog keeps its header and tabs on screen while a tab scrolls", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  await settingsTab(app.page, "Sorting");
  const viewport = app.page.viewportSize();
  const box = await dialog.boundingBox();
  expect(box).not.toBeNull();
  if (box && viewport) expect(box.y + box.height).toBeLessThanOrEqual(viewport.height);
  await expect(dialog.getByRole("heading", { name: "Settings" })).toBeInViewport();
  await expect(dialog.getByRole("tab", { name: "Sorting" })).toBeInViewport();
});

/** Path text with one kind of separator, so the comparison doesn't depend on how it was joined. */
function normalized(path: string): string {
  return path.replaceAll("\\", "/").replace(/\/+/g, "/");
}

test("with nothing saved, the config folder shows the one the game uses", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const section = app.page.getByRole("dialog").getByRole("region", { name: "Config folder" });
  const detected = section.getByTestId("detected-path");
  await expect(detected).toContainText("Detected: ");
  const shown = (await detected.textContent())?.replace("Detected: ", "") ?? "";
  expect(normalized(shown)).toBe(normalized(app.sandbox.configFolder));
});

test("a saved game folder shows no detected one, and going back to auto-detect does", async ({
  app,
}) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = app.page.getByRole("dialog");
  await expect(
    dialog.getByRole("region", { name: "Game folder" }).getByTestId("detected-path"),
  ).toHaveCount(0);
  await dialog.getByRole("button", { name: "Use auto-detection" }).click();
  await expect(dialog).toBeHidden();

  await chooseMenuItem(app.page, "File", "Settings…");
  const detected = dialog.getByRole("region", { name: "Game folder" }).getByTestId("detected-path");
  // The sandbox has no Steam install, so the game is only found on machines that have one.
  await expect(detected).toHaveText(/^(Detected: .+|Not detected)$/);
});
