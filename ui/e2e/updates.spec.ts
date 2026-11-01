import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import type { GithubRelease } from "./github-server";
import { WORKSHOP_UPDATED } from "./sandbox";
import { steamHelperArgs } from "./steam-helper";
import { steamCmdScript } from "./steamcmd";
import { button, chooseMenuItem, menuItem, modRow, settingsDialog, settingsTab } from "./ui";

// 1000000001 (Test Workshop Mod) changed on Steam after it was installed;
// 1000000002 (Test Mod A) is as new as Steam's copy.
const NEWER = 1_800_000_000;

test.describe("with a newer version on Steam", () => {
  test.use({
    steam: {
      items: [
        { id: "1000000001", title: "Test Workshop Mod", time_updated: NEWER },
        { id: "1000000002", title: "Test Mod A", time_updated: WORKSHOP_UPDATED["1000000002"] },
      ],
    },
  });

  test("Check for updates lists only the outdated mod", async ({ app }) => {
    await chooseMenuItem(app.page, "Mods", "Check for mod updates");
    const dialog = app.page.getByRole("dialog", { name: "Updates" });
    const entries = dialog.getByTestId("update-entry");
    await expect(entries).toHaveCount(1);
    const [entry] = await entries.all();
    await expect(entry).toContainText("Test Workshop Mod");
    await expect(entry).toContainText(
      new Date(WORKSHOP_UPDATED["1000000001"] * 1000).toLocaleDateString("en"),
    );
    await expect(entry).toContainText(new Date(NEWER * 1000).toLocaleDateString("en"));
    await expect(entry.getByRole("button", { name: "Open page" })).toBeVisible();
    expect(app.steamApi?.requests).toHaveLength(1);
    expect(app.steamApi?.requests[0]).toContain("itemcount=2");
  });
});

test.describe("with every mod up to date", () => {
  test.use({
    steam: {
      items: [
        {
          id: "1000000001",
          title: "Test Workshop Mod",
          time_updated: WORKSHOP_UPDATED["1000000001"],
        },
        { id: "1000000002", title: "Test Mod A", time_updated: WORKSHOP_UPDATED["1000000002"] },
      ],
    },
  });

  test("the dialog says so", async ({ app }) => {
    await chooseMenuItem(app.page, "Mods", "Check for mod updates");
    const dialog = app.page.getByRole("dialog", { name: "Updates" });
    await expect(dialog.getByText("All mods are up to date")).toBeVisible();
    await expect(dialog.getByTestId("update-entry")).toHaveCount(0);
  });
});

test("an unreachable server shows an error and the app keeps working", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Check for mod updates");
  await expect(app.page.getByText(/Download failed/).first()).toBeVisible();
  await expect(app.page.getByRole("dialog")).toHaveCount(0);
  await expect(await menuItem(app.page, "Mods", "Check for mod updates")).toBeEnabled();
  await app.page.keyboard.press("Escape");
  await expect(button(app.page, "Sort")).toBeEnabled();
});

// A mod installed from GitHub at v1.0 whose repository has v2.0, next to the
// Workshop mod that changed on Steam: the two sources "Update all" works on.
const REPO = "owner/ghmod";
const GITHUB_ID = "test.mod.github";
const WORKSHOP_ITEM = "1000000001";
const GITHUB_MOD = "steam-library/steamapps/common/RimWorld/Mods/ghmod/About/About.xml";

const RELEASES: GithubRelease[] = [
  {
    tag: "v2.0",
    assets: [{ name: "ghmod-2.0.zip", modName: "GH Mod 2.0", packageId: GITHUB_ID }],
  },
  {
    tag: "v1.0",
    assets: [{ name: "ghmod-1.0.zip", modName: "GH Mod 1.0", packageId: GITHUB_ID }],
  },
];

const OUTDATED_STEAM = {
  items: [
    { id: WORKSHOP_ITEM, title: "Test Workshop Mod", time_updated: NEWER },
    { id: "1000000002", title: "Test Mod A", time_updated: WORKSHOP_UPDATED["1000000002"] },
  ],
};

const outdatedMods = {
  steam: OUTDATED_STEAM,
  githubApi: { repo: REPO, releases: RELEASES },
  seedFiles: {
    [GITHUB_MOD]: `<ModMetaData><name>GH Mod 1.0</name><packageId>${GITHUB_ID}</packageId></ModMetaData>`,
    "oxisort/rimworld/github-mods.json": JSON.stringify({
      mods: [{ folder: "ghmod", repo: REPO, tag: "v1.0", asset: "ghmod-1.0.zip" }],
    }),
  },
};

const updatesDialog = (app: App) => app.page.getByRole("dialog", { name: "Updates" });
const githubRow = (app: App) => modRow(app.page, "inactive", GITHUB_ID);

async function appSettings(app: App): Promise<Record<string, unknown>> {
  return JSON.parse(await readFile(join(app.sandbox.configDir, "app.json"), "utf8"));
}

test.describe("update all with SteamCMD installed", () => {
  test.use({
    ...outdatedMods,
    steamCmd: {
      items: [{ id: WORKSHOP_ITEM, name: "Test Workshop Mod", packageId: "test.mod.workshop" }],
    },
  });

  test("lists both sources and updates the GitHub mod and the Workshop mod", async ({ app }) => {
    await chooseMenuItem(app.page, "Mods", "Check for mod updates");
    const entries = updatesDialog(app).getByTestId("update-entry");
    await expect(entries).toHaveCount(2);
    await expect(entries.filter({ hasText: "GH Mod 1.0" })).toContainText("v1.0");
    await expect(entries.filter({ hasText: "GH Mod 1.0" })).toContainText("v2.0");
    await updatesDialog(app).getByRole("button", { name: "Update all (2)" }).click();

    const download = app.page
      .getByTestId("steamcmd-item")
      .and(app.page.locator(`[data-item-id="${WORKSHOP_ITEM}"]`));
    await expect(download).toHaveAttribute("data-state", "Downloaded");
    expect(await steamCmdScript(app.sandbox)).toContain(
      `workshop_download_item 294100 ${WORKSHOP_ITEM} validate`,
    );
    await expect(app.page.getByText("Updated 2 mods: GH Mod 1.0, Test Workshop Mod")).toBeVisible();
    await expect(githubRow(app)).toContainText("GH Mod 2.0");
    const records = join(app.sandbox.configDir, "rimworld", "github-mods.json");
    expect(JSON.parse(await readFile(records, "utf8")).mods[0]).toMatchObject({ tag: "v2.0" });
  });

  test("the Mods menu updates everything without listing it first", async ({ app }) => {
    await chooseMenuItem(app.page, "Mods", "Update all mods");
    await expect(app.page.getByText(/Updated 2 mods/)).toBeVisible();
    await expect(updatesDialog(app)).toHaveCount(0);
    await expect(githubRow(app)).toContainText("GH Mod 2.0");
  });
});

test.describe("update all without SteamCMD", () => {
  test.use({
    ...outdatedMods,
    steamHelperReport: { status: "done", subscribed: [WORKSHOP_ITEM], failed: [] },
  });

  test("asks Steam to download the Workshop mod and updates the GitHub one", async ({ app }) => {
    await chooseMenuItem(app.page, "Mods", "Check for mod updates");
    await updatesDialog(app).getByRole("button", { name: "Update all (2)" }).click();
    await expect(app.page.getByText("Steam is downloading 1 mods.")).toBeVisible();
    await expect(app.page.getByText("Updated 1 mods: GH Mod 1.0")).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-subscribe",
      "294100",
      WORKSHOP_ITEM,
    ]);
    await expect(githubRow(app)).toContainText("GH Mod 2.0");
  });
});

test.describe("when a source can't update a mod", () => {
  test.use({
    ...outdatedMods,
    steamHelperReport: {
      status: "done",
      subscribed: [],
      failed: [{ id: WORKSHOP_ITEM, reason: "Access denied" }],
    },
  });

  test("the summary says which mod failed and why, and the other source still updates", async ({
    app,
  }) => {
    await chooseMenuItem(app.page, "Mods", "Check for mod updates");
    await updatesDialog(app).getByRole("button", { name: "Update all (2)" }).click();
    await expect(
      app.page.getByText("Couldn't update Test Workshop Mod: Access denied"),
    ).toBeVisible();
    await expect(app.page.getByText("Updated 1 mods: GH Mod 1.0")).toBeVisible();
    await expect(githubRow(app)).toContainText("GH Mod 2.0");
  });
});

test.describe("when SteamCMD can't download an item", () => {
  test.use({
    ...outdatedMods,
    steamCmd: { items: [{ id: WORKSHOP_ITEM, fails: "No subscription" }] },
  });

  test("the summary names the item and SteamCMD's reason", async ({ app }) => {
    await chooseMenuItem(app.page, "Mods", "Update all mods");
    await expect(
      app.page.getByText(/Couldn't update Test Workshop Mod: .*No subscription/),
    ).toBeVisible();
    await expect(app.page.getByText("Updated 1 mods: GH Mod 1.0")).toBeVisible();
  });
});

test.describe("checking for updates on startup", () => {
  test.use({ ...outdatedMods, appSettings: { check_mod_updates_on_start: true } });

  test("a toast says how many mods have updates and opens their list", async ({ app }) => {
    await expect(app.page.getByText("2 mods have updates available.")).toBeVisible();
    await expect(updatesDialog(app)).toHaveCount(0);
    await app.page.getByRole("button", { name: "View" }).click();
    await expect(updatesDialog(app).getByTestId("update-entry")).toHaveCount(2);
    expect(app.steamApi?.requests).toHaveLength(1);
    expect(app.githubApi?.requests.length).toBeGreaterThan(0);
  });
});

test.describe("checking for updates on startup with everything up to date", () => {
  test.use({
    appSettings: { check_mod_updates_on_start: true },
    steam: {
      items: [
        {
          id: WORKSHOP_ITEM,
          title: "Test Workshop Mod",
          time_updated: WORKSHOP_UPDATED[WORKSHOP_ITEM],
        },
        { id: "1000000002", title: "Test Mod A", time_updated: WORKSHOP_UPDATED["1000000002"] },
      ],
    },
  });

  test("looks once and says nothing", async ({ app }) => {
    await expect.poll(() => app.steamApi?.requests.length).toBe(1);
    await expect(app.page.getByText(/have updates available/)).toHaveCount(0);
    await expect(updatesDialog(app)).toHaveCount(0);
  });
});

test.describe("without the startup option", () => {
  test.use(outdatedMods);

  test("the mods are not looked at when the app starts", async ({ app }) => {
    await expect(app.page.getByTestId("active-list")).toBeVisible();
    await expect(app.page.getByText(/have updates available/)).toHaveCount(0);
    expect(app.steamApi?.requests).toHaveLength(0);
    expect(app.githubApi?.requests).toEqual([]);
  });

  test("Settings > Application turns it on and saves it", async ({ app }) => {
    await chooseMenuItem(app.page, "File", "Settings…");
    await settingsTab(app.page, "Application");
    const option = settingsDialog(app.page).getByRole("checkbox", {
      name: "Check for mod updates when Oxisort starts",
    });
    await expect(option).not.toBeChecked();
    await option.click();
    await expect.poll(async () => (await appSettings(app)).check_mod_updates_on_start).toBe(true);
    await expect(option).toBeChecked();
  });
});
