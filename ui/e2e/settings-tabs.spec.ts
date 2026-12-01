import { expect, test } from "./app";
import { chooseMenuItem, settingsDialog, settingsTab } from "./ui";

const PAGES = [
  "Appearance",
  "Application",
  "SteamCMD",
  "Textures",
  "Folders",
  "Game",
  "Sorting",
  "Databases",
];

test("the settings are grouped in sidebar pages and each one shows only its own sections", async ({
  app,
}) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = settingsDialog(app.page);
  const sidebar = dialog.getByRole("navigation", { name: "Settings" });
  // One group of game pages per registered game: RimWorld, Project Zomboid, Bannerlord, Factorio.
  const gamePages = ["Default", ...PAGES.slice(4)];
  await expect(sidebar.getByRole("button")).toHaveText([
    ...PAGES.slice(0, 4),
    ...gamePages,
    ...gamePages,
    ...gamePages,
    ...gamePages,
  ]);
  await expect(sidebar.getByRole("button", { name: "Folders" }).first()).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(dialog.getByRole("textbox", { name: "Game folder" })).toBeVisible();
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).toHaveCount(0);

  await settingsTab(app.page, "Game");
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).toBeVisible();
  await expect(dialog.getByRole("textbox", { name: "Game folder" })).toHaveCount(0);

  await settingsTab(app.page, "Textures");
  await expect(dialog.getByRole("heading", { name: "Texture optimization (todds)" })).toBeVisible();
  await expect(dialog.getByRole("checkbox", { name: "Launch through Steam" })).toHaveCount(0);

  await settingsTab(app.page, "Appearance");
  await expect(dialog.getByRole("combobox", { name: "Language" })).toBeVisible();
  await expect(dialog.getByRole("heading", { name: "Texture optimization (todds)" })).toHaveCount(
    0,
  );

  await settingsTab(app.page, "Application");
  await expect(dialog.getByRole("checkbox", { name: /Scan again/ })).toBeVisible();
  await expect(dialog.getByRole("combobox", { name: "Language" })).toHaveCount(0);
});

test("an edit in a page is still there after visiting the others", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = settingsDialog(app.page);
  await settingsTab(app.page, "Game");
  await dialog.getByRole("textbox", { name: "Custom arguments" }).fill("-nolog");

  for (const tab of ["Sorting", "Textures", "Folders", "Game"]) await settingsTab(app.page, tab);

  await expect(dialog.getByRole("textbox", { name: "Custom arguments" })).toHaveValue("-nolog");
});

test("the dialog keeps its header and sidebar on screen while a page scrolls", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  const dialog = settingsDialog(app.page);
  await settingsTab(app.page, "Sorting");
  const viewport = app.page.viewportSize();
  const box = await dialog.boundingBox();
  expect(box).not.toBeNull();
  if (box && viewport) expect(box.y + box.height).toBeLessThanOrEqual(viewport.height);
  await expect(dialog.getByRole("heading", { name: "Sorting", level: 2 })).toBeInViewport();
  await expect(
    dialog
      .getByRole("navigation", { name: "Settings" })
      .getByRole("button", { name: "Sorting" })
      .first(),
  ).toBeInViewport();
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
  // Saving doesn't close the dialog.
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  await chooseMenuItem(app.page, "File", "Settings…");
  const detected = dialog.getByRole("region", { name: "Game folder" }).getByTestId("detected-path");
  // The sandbox has no Steam install, so the game is only found on machines that have one.
  await expect(detected).toHaveText(/^(Detected: .+|Not detected)$/);
});
