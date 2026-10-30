import type { Page } from "@playwright/test";

import { expect, test, type App } from "./app";
import { WORKSHOP_UPDATED, openedUrls, readSettings, setWorkshopUpdated } from "./sandbox";
import { chooseMenuItem, listIds, modRow, settingsTab } from "./ui";

const DAY = 24 * 60 * 60;
const now = () => Math.floor(Date.now() / 1000);

/** The Workshop updated test.mod.workshop two days ago and test.mod.a long ago. */
async function updateWorkshopMod(app: App) {
  await setWorkshopUpdated(app.sandbox, {
    "1000000001": now() - 2 * DAY,
    "1000000002": WORKSHOP_UPDATED["1000000002"],
  });
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(recentMark(app.page, "test.mod.workshop")).toBeVisible();
}

function recentMark(page: Page, id: string) {
  return modRow(page, "active", id).getByTestId("recent-mark");
}

async function setDays(page: Page, days: string) {
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Sorting");
  const dialog = page.getByRole("dialog");
  const field = dialog.getByRole("spinbutton", { name: "Days that count as recent" });
  await field.fill(days);
  await field.press("Enter");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

test("a mod the Workshop updated recently is marked, and its mark opens the changelog", async ({
  app,
}) => {
  await updateWorkshopMod(app);
  // The Workshop time wins over the folder time: test.mod.a's files are 30 days old, and so is its Workshop copy.
  await expect(recentMark(app.page, "test.mod.a")).toHaveCount(0);
  // Without a Workshop time the folder's counts, but there is no changelog to open.
  await expect(recentMark(app.page, "ludeon.rimworld")).toBeVisible();
  await expect(
    recentMark(app.page, "ludeon.rimworld").and(app.page.getByRole("button")),
  ).toHaveCount(0);

  await recentMark(app.page, "test.mod.workshop").click();
  await expect
    .poll(() => openedUrls(app.sandbox))
    .toEqual(["https://steamcommunity.com/sharedfiles/filedetails/changelog/1000000001"]);
});

test("the counter narrows both lists to the recently updated mods and back", async ({ app }) => {
  await updateWorkshopMod(app);
  const everyone = await listIds(app.page, "active");
  const counter = app.page.getByTestId("recent-counter");
  await expect(counter).toBeVisible();

  await counter.click();
  await expect(counter).toHaveAttribute("aria-pressed", "true");
  await expect
    .poll(() => listIds(app.page, "active"))
    .toEqual(["ludeon.rimworld", "test.mod.workshop", "ludeon.rimworld.biotech"]);

  await counter.click();
  await expect.poll(() => listIds(app.page, "active")).toEqual(everyone);
});

test("the days are a setting that the marks follow", async ({ app }) => {
  await updateWorkshopMod(app);
  await setDays(app.page, "1");
  await expect.poll(async () => (await readSettings(app.sandbox)).recent_update_days).toBe(1);
  await expect(recentMark(app.page, "test.mod.workshop")).toHaveCount(0);

  await setDays(app.page, "3");
  await expect.poll(async () => (await readSettings(app.sandbox)).recent_update_days).toBe(3);
  await expect(recentMark(app.page, "test.mod.workshop")).toBeVisible();

  await chooseMenuItem(app.page, "File", "Settings…");

  await settingsTab(app.page, "Sorting");
  await expect(
    app.page.getByRole("dialog").getByRole("spinbutton", { name: "Days that count as recent" }),
  ).toHaveValue("3");
});

test.describe("with a newer version on Steam", () => {
  test.use({
    steam: {
      items: [
        {
          id: "1000000001",
          title: "Test Workshop Mod",
          time_updated: WORKSHOP_UPDATED["1000000001"],
        },
        { id: "1000000002", title: "Test Mod A", time_updated: now() - DAY },
      ],
    },
  });

  test("the update check brings the Workshop's time to the marks", async ({ app }) => {
    await expect(recentMark(app.page, "test.mod.a")).toHaveCount(0);
    await chooseMenuItem(app.page, "Mods", "Check for mod updates");
    await expect(app.page.getByRole("dialog", { name: "Updates" })).toBeVisible();
    await app.page.keyboard.press("Escape");

    await expect(recentMark(app.page, "test.mod.a")).toBeVisible();
    await recentMark(app.page, "test.mod.a").click();
    await expect
      .poll(() => openedUrls(app.sandbox))
      .toEqual(["https://steamcommunity.com/sharedfiles/filedetails/changelog/1000000002"]);
  });
});
