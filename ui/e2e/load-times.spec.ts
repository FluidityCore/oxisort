import { expect, test } from "./app";
import { readSettings, writeStartupImpact } from "./sandbox";
import { chooseMenuItem, modRow, settingsTab } from "./ui";

const TIMES = { "ludeon.rimworld": 420, "test.mod.a": 2300.4, "test.mod.workshop": 7000 };

async function toggleHidden(page: import("@playwright/test").Page) {
  await chooseMenuItem(page, "File", "Settings…");
  await settingsTab(page, "Game");
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("checkbox", { name: "Show each mod's load time" }).click();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

test("without the report no load time is shown", async ({ app }) => {
  await expect(modRow(app.page, "active", "test.mod.a")).toBeVisible();
  await expect(app.page.getByTestId("load-time")).toHaveCount(0);
});

test("each mod shows its load time, colored by how slow it is", async ({ app }) => {
  await writeStartupImpact(app.sandbox, TIMES);
  await app.page.getByRole("button", { name: "Rescan" }).click();

  const time = (id: string) => modRow(app.page, "active", id).getByTestId("load-time");
  await expect(time("ludeon.rimworld")).toHaveText("420 ms");
  await expect(time("ludeon.rimworld")).toHaveAttribute("data-level", "fast");
  await expect(time("test.mod.a")).toHaveText("2300 ms");
  await expect(time("test.mod.a")).toHaveAttribute("data-level", "slow");
  await expect(time("test.mod.workshop")).toHaveText("7000 ms");
  await expect(time("test.mod.workshop")).toHaveAttribute("data-level", "verySlow");
  // A mod the report doesn't name shows nothing.
  await expect(time("ludeon.rimworld.biotech")).toHaveCount(0);
  await expect(app.page.getByTestId("load-time")).toHaveCount(3);
});

test("the setting hides the load times and brings them back", async ({ app }) => {
  await writeStartupImpact(app.sandbox, TIMES);
  await app.page.getByRole("button", { name: "Rescan" }).click();
  await expect(app.page.getByTestId("load-time")).toHaveCount(3);

  await toggleHidden(app.page);
  await expect.poll(async () => (await readSettings(app.sandbox)).hide_load_times).toBe(true);
  await expect(app.page.getByTestId("load-time")).toHaveCount(0);

  await toggleHidden(app.page);
  await expect(app.page.getByTestId("load-time")).toHaveCount(3);
  expect((await readSettings(app.sandbox)).hide_load_times).toBe(false);
});
