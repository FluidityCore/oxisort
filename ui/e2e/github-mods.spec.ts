import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import type { GithubRelease } from "./github-server";
import { chooseMenuItem, modRow } from "./ui";

const REPO = "owner/ghmod";
const REPO_URL = `https://github.com/${REPO}`;
const ID = "test.mod.github";

const asset = (name: string, modName: string) => ({ name, modName, packageId: ID });

// Newest first, like the API: the pre-release is newer than the latest stable one.
const RELEASES: GithubRelease[] = [
  { tag: "v2.1-beta", prerelease: true, assets: [asset("ghmod-2.1-beta.zip", "GH Mod 2.1 beta")] },
  {
    tag: "v2.0",
    title: "Two",
    assets: [asset("ghmod-2.0.zip", "GH Mod 2.0"), asset("ghmod-2.0-lite.zip", "GH Mod 2.0 lite")],
  },
  { tag: "v1.0", assets: [asset("ghmod-1.0.zip", "GH Mod 1.0")] },
];

test.use({ githubApi: { repo: REPO, releases: RELEASES } });

const installDialog = (app: App) =>
  app.page.getByRole("dialog", { name: "Install a GitHub release" });
const panel = (app: App) => app.page.getByRole("dialog", { name: "GitHub mods" });
const rowName = (app: App) => modRow(app.page, "inactive", ID);

async function records(app: App): Promise<{ mods: Array<Record<string, unknown>> }> {
  const file = join(app.sandbox.configDir, "rimworld", "github-mods.json");
  return JSON.parse(await readFile(file, "utf8")) as { mods: Array<Record<string, unknown>> };
}

async function installRelease(app: App, tag: string): Promise<void> {
  await chooseMenuItem(app.page, "Mods", "Add mod", "GitHub release");
  const dialog = installDialog(app);
  await dialog.getByRole("textbox", { name: "GitHub repository" }).fill(REPO_URL);
  await dialog.getByRole("button", { name: "Find releases" }).click();
  await dialog.getByRole("combobox", { name: "Release", exact: true }).selectOption(tag);
  await dialog.getByRole("button", { name: "Install", exact: true }).click();
  await expect(dialog).toBeHidden();
}

test("installs a chosen release and its zip, listing only the published ones", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Add mod", "GitHub release");
  const dialog = installDialog(app);
  await dialog.getByRole("textbox", { name: "GitHub repository" }).fill(REPO_URL);
  await dialog.getByRole("button", { name: "Find releases" }).click();
  const versions = dialog.getByRole("combobox", { name: "Release", exact: true });
  await expect(versions.locator("option")).toHaveText([
    "v2.1-beta (pre-release)",
    "v2.0 — Two",
    "v1.0",
  ]);
  await versions.selectOption("v2.0");
  const files = dialog.getByRole("combobox", { name: "Zip file", exact: true });
  await expect(files.locator("option")).toHaveText(["ghmod-2.0.zip", "ghmod-2.0-lite.zip"]);
  await files.selectOption("ghmod-2.0-lite.zip");
  await dialog.getByRole("button", { name: "Install", exact: true }).click();
  await expect(rowName(app)).toContainText("GH Mod 2.0 lite");
  expect(await records(app)).toEqual({
    mods: [
      { folder: "ghmod", repo: REPO, tag: "v2.0", asset: "ghmod-2.0-lite.zip", auto_update: false },
    ],
  });
  expect(app.githubApi?.agents.every((agent) => agent === "Oxisort")).toBe(true);
});

test("offers the releases when the Git address is a GitHub repository", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Add mod", "Git repository");
  const add = app.page.getByRole("dialog", { name: "Add Git repository" });
  await add.getByRole("textbox", { name: "Mod URL" }).fill("https://example.invalid/mod.git");
  await expect(add.getByRole("button", { name: "Choose a release…" })).toBeHidden();
  await add.getByRole("textbox", { name: "Mod URL" }).fill(`${REPO_URL}.git`);
  await add.getByRole("button", { name: "Choose a release…" }).click();
  const dialog = installDialog(app);
  await expect(dialog.getByRole("combobox", { name: "Release", exact: true })).toBeVisible();
  await expect(dialog.getByRole("textbox", { name: "GitHub repository" })).toHaveValue(
    `${REPO_URL}.git`,
  );
});

test("a repository GitHub does not know shows the error and installs nothing", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Add mod", "GitHub release");
  const dialog = installDialog(app);
  await dialog.getByRole("textbox", { name: "GitHub repository" }).fill("owner/other");
  await dialog.getByRole("button", { name: "Find releases" }).click();
  await expect(app.page.getByText(/404/)).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Install", exact: true })).toBeDisabled();
});

test("the panel checks for updates and updates the selected mods", async ({ app }) => {
  await installRelease(app, "v1.0");
  await expect(rowName(app)).toContainText("GH Mod 1.0");
  await chooseMenuItem(app.page, "Mods", "GitHub mods…");
  const entry = panel(app).getByTestId("github-mod");
  await expect(entry).toContainText("v1.0");
  await panel(app).getByRole("button", { name: "Check for updates" }).click();
  await expect(entry).toContainText("v2.0 available");
  await expect(panel(app).getByRole("checkbox", { name: "Select GH Mod 1.0" })).toBeChecked();
  await panel(app).getByRole("button", { name: "Update selected (1)" }).click();
  await expect(rowName(app)).toContainText("GH Mod 2.0");
  await expect(entry).toContainText("v2.0");
  await expect(entry).not.toContainText("available");
  expect((await records(app)).mods[0]).toMatchObject({ tag: "v2.0", asset: "ghmod-2.0.zip" });
});

test("changes the version from the mod details, replacing the installed folder", async ({
  app,
}) => {
  await installRelease(app, "v2.0");
  await rowName(app).click();
  const source = app.page.getByTestId("github-source");
  await expect(source).toContainText("owner/ghmod v2.0");
  await app.page.getByRole("button", { name: "Change version" }).click();
  const dialog = app.page.getByRole("dialog", { name: "Change version of GH Mod 2.0" });
  const versions = dialog.getByRole("combobox", { name: "Release", exact: true });
  await expect(versions.locator("option")).toHaveText([
    "v2.1-beta (pre-release)",
    "v2.0 — Two [installed]",
    "v1.0",
  ]);
  await versions.selectOption("v2.0");
  await expect(dialog.getByRole("button", { name: "Change version" })).toBeDisabled();
  await versions.selectOption("v1.0");
  await dialog.getByRole("button", { name: "Change version" }).click();
  await expect(rowName(app)).toContainText("GH Mod 1.0");
  // The rescan clears the selection.
  await rowName(app).click();
  await expect(source).toContainText("owner/ghmod v1.0");
  expect((await records(app)).mods).toHaveLength(1);
  expect((await records(app)).mods[0]).toMatchObject({ tag: "v1.0", asset: "ghmod-1.0.zip" });
});

test("the auto-update choice is kept per mod", async ({ app }) => {
  await installRelease(app, "v1.0");
  await chooseMenuItem(app.page, "Mods", "GitHub mods…");
  const toggle = panel(app).getByRole("checkbox", { name: "Auto-update GH Mod 1.0" });
  await expect(toggle).not.toBeChecked();
  await toggle.click();
  await expect(toggle).toBeChecked();
  expect((await records(app)).mods[0]).toMatchObject({ auto_update: true });
});

const OLD_MOD = "steam-library/steamapps/common/RimWorld/Mods/ghmod/About/About.xml";

test.describe("with a mod that updates itself", () => {
  test.use({
    seedFiles: {
      [OLD_MOD]: `<ModMetaData><name>GH Mod 1.0</name><packageId>${ID}</packageId></ModMetaData>`,
      "oxisort/rimworld/github-mods.json": JSON.stringify({
        mods: [
          { folder: "ghmod", repo: REPO, tag: "v1.0", asset: "ghmod-1.0.zip", auto_update: true },
          { folder: "gone", repo: "owner/gone", tag: "v1", asset: "gone.zip", auto_update: true },
        ],
      }),
    },
  });

  test("updates it in the background when the app starts", async ({ app }) => {
    await expect(rowName(app)).toContainText("GH Mod 2.0");
    await expect(app.page.getByText("Updated from GitHub: GH Mod 1.0")).toBeVisible();
    expect(await records(app)).toMatchObject({
      mods: expect.arrayContaining([expect.objectContaining({ folder: "ghmod", tag: "v2.0" })]),
    });
  });
});

test.describe("with a mod that doesn't update itself", () => {
  test.use({
    seedFiles: {
      [OLD_MOD]: `<ModMetaData><name>GH Mod 1.0</name><packageId>${ID}</packageId></ModMetaData>`,
      "oxisort/rimworld/github-mods.json": JSON.stringify({
        mods: [{ folder: "ghmod", repo: REPO, tag: "v1.0", asset: "ghmod-1.0.zip" }],
      }),
    },
  });

  test("leaves it on its version at startup", async ({ app }) => {
    await expect(rowName(app)).toContainText("GH Mod 1.0");
    expect(app.githubApi?.requests).toEqual([]);
  });
});
