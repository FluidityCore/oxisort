import { expect, test, type App } from "./app";
import { steamHelperArgs } from "./steam-helper";
import { listIds, modRow } from "./ui";

const LOCAL = "test.mod.a";
const WORKSHOP = "test.mod.workshop";
const WORKSHOP_ITEM = "1000000001";

async function openMenu(app: App, id: string) {
  await modRow(app.page, "active", id).click({ button: "right" });
  await expect(app.page.getByRole("menu")).toBeVisible();
}

function menuItem(app: App, name: string | RegExp) {
  return app.page.getByRole("menuitem", { name });
}

async function unsubscribe(app: App, id: string) {
  await openMenu(app, id);
  await menuItem(app, /Unsubscribe/).click();
  await app.page.getByRole("button", { name: "Unsubscribe", exact: true }).click();
}

test("only workshop mods can be unsubscribed from, and only local ones deleted", async ({
  app,
}) => {
  await openMenu(app, LOCAL);
  await expect(menuItem(app, /^Delete…$/)).toBeVisible();
  await expect(menuItem(app, /Unsubscribe/)).toHaveCount(0);
  await app.page.keyboard.press("Escape");

  await openMenu(app, WORKSHOP);
  await expect(menuItem(app, /Unsubscribe/)).toBeVisible();
  await expect(menuItem(app, /^Delete…$/)).toHaveCount(0);
});

test.describe("when Steam unsubscribes", () => {
  test.use({ steamHelperReport: { status: "done", unsubscribed: [WORKSHOP_ITEM], failed: [] } });

  test("asks, then reports that Steam will remove the files", async ({ app }) => {
    await openMenu(app, WORKSHOP);
    await menuItem(app, /Unsubscribe/).click();
    await expect(app.page.getByText("Unsubscribe from this mod?")).toBeVisible();
    await expect(app.page.getByTestId("unsubscribe-list")).toContainText("Test Workshop Mod");
    await expect(app.page.getByTestId("unsubscribe-siblings")).toHaveCount(0);
    await app.page.getByRole("button", { name: "Cancel" }).click();
    await expect(app.page.getByTestId("unsubscribe-list")).toHaveCount(0);

    await unsubscribe(app, WORKSHOP);
    await expect(
      app.page.getByText("Unsubscribed from 1 mod. Steam will remove it shortly."),
    ).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual([
      "--steam-unsubscribe",
      "294100",
      WORKSHOP_ITEM,
    ]);
  });
});

test.describe("when Steam isn't running", () => {
  test.use({ steamHelperReport: { status: "steam_not_running", message: "no client" } });

  test("shows an error", async ({ app }) => {
    await unsubscribe(app, WORKSHOP);
    await expect(app.page.getByText(/Steam isn't running/)).toBeVisible();
  });
});

test.describe("when Steam refuses an item", () => {
  test.use({
    steamHelperReport: {
      status: "done",
      unsubscribed: [],
      failed: [{ id: WORKSHOP_ITEM, reason: "Access denied" }],
    },
  });

  test("shows which mod failed and why", async ({ app }) => {
    await unsubscribe(app, WORKSHOP);
    await expect(
      app.page.getByText(`Couldn't unsubscribe from ${WORKSHOP}: Access denied`),
    ).toBeVisible();
  });
});

const PZ_ITEM = "1000000020";
const PZ_ITEM_DIR = `steam-library/steamapps/workshop/content/108600/${PZ_ITEM}/mods`;

/** A Project Zomboid install whose one Workshop item holds three mods, two of them active. */
const ZOMBOID_FILES = {
  "steam-library/steamapps/common/ProjectZomboid/media/lua/shared/readme.txt":
    "Fake game folder.\n",
  "home/Zomboid/version.txt": "42.21.0 e2e\n",
  [`${PZ_ITEM_DIR}/TestPzView/42/mod.info`]: "name=Test PZ View\nid=TestPzView\n",
  [`${PZ_ITEM_DIR}/TestPzViewServer/42/mod.info`]:
    "name=Test PZ View Server\nid=TestPzViewServer\n",
  [`${PZ_ITEM_DIR}/TestPzCamera/42/mod.info`]: "name=Test PZ Camera\nid=TestPzCamera\n",
  "home/Zomboid/mods/default.txt":
    "VERSION = 1,\n\nmods\n{\n    mod = TestPzView,\n    mod = TestPzCamera,\n}\n\nmaps\n{\n    map = Muldraugh, KY,\n}\n",
};

async function openZomboid(app: App): Promise<void> {
  const page = app.page;
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("button", { name: "Games", exact: true }).click();
  const card = page.getByRole("article", { name: "Project Zomboid", exact: true });
  await expect(card).toContainText("Detected");
  await card.getByRole("button").first().click();
  await page
    .getByRole("article", { name: "Default", exact: true })
    .getByRole("button", { name: "Open", exact: true })
    .click();
  await expect.poll(() => listIds(page, "active")).toEqual(["TestPzView", "TestPzCamera"]);
}

test.describe("with a Workshop item that holds several mods", () => {
  test.use({
    seedFiles: ZOMBOID_FILES,
    steamHelperReport: { status: "done", unsubscribed: [PZ_ITEM], failed: [] },
  });

  test("names the other mods that leave with it and waits until that is accepted", async ({
    app,
  }) => {
    const page = app.page;
    await openZomboid(app);
    await openMenu(app, "TestPzView");
    await menuItem(app, /Unsubscribe/).click();
    await expect(page.getByTestId("unsubscribe-list")).toHaveText("Test PZ View");
    const siblings = page.getByTestId("unsubscribe-siblings");
    await expect(siblings.locator("li")).toHaveCount(2);
    await expect(siblings.locator('[data-mod-id="TestPzCamera"]')).toHaveText(
      /Test PZ Camera\s*In the active list/,
    );
    await expect(siblings.locator('[data-mod-id="TestPzViewServer"]')).toHaveText(
      "Test PZ View Server",
    );

    const confirm = page.getByRole("button", { name: "Unsubscribe", exact: true });
    await expect(confirm).toBeDisabled();
    await page
      .getByRole("checkbox", { name: "I understand that these 2 mods are removed too" })
      .check();
    await confirm.click();
    await expect(
      page.getByText("Unsubscribed from 3 mods. Steam will remove them shortly."),
    ).toBeVisible();
    expect(await steamHelperArgs(app.sandbox)).toEqual(["--steam-unsubscribe", "108600", PZ_ITEM]);
  });

  for (const [option, confirmLabel] of [
    ["Delete and unsubscribe…", "Delete and unsubscribe"],
    ["Convert to local…", "Convert"],
  ]) {
    test(`${option} names the other mods that leave with the item too`, async ({ app }) => {
      const page = app.page;
      await openZomboid(app);
      await openMenu(app, "TestPzView");
      await menuItem(app, "Delete and convert").click();
      await page.getByRole("menuitem", { name: option, exact: true }).click();
      const dialog = page.getByRole("alertdialog");
      await expect(dialog.getByTestId("unsubscribe-siblings").locator("li")).toHaveCount(2);
      const confirm = dialog.getByRole("button", { name: confirmLabel, exact: true });
      await expect(confirm).toBeDisabled();
      await dialog
        .getByRole("checkbox", { name: "I understand that these 2 mods are removed too" })
        .check();
      await expect(confirm).toBeEnabled();
    });
  }
});
