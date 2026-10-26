import { expect, test } from "./app";
import { WORKSHOP_UPDATED } from "./sandbox";
import { button, chooseMenuItem, menuItem } from "./ui";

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
