import { expect, test } from "./app";
import { button } from "./ui";

test.describe("with a single registered game", () => {
  test("breadcrumbs replace the selector and the game loads", async ({ app }) => {
    await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
    const navigation = app.page.getByRole("navigation", { name: "Navigation" });
    await expect(navigation.getByRole("button", { name: "RimWorld", exact: true })).toBeVisible();
    await expect(button(app.page, /^Game$/)).toHaveCount(0);
    await navigation.getByRole("button", { name: "Oxisort", exact: true }).click();
    await expect(app.page.getByRole("heading", { name: "Games", exact: true })).toBeVisible();
    const card = app.page.getByRole("article", { name: "RimWorld", exact: true });
    await expect(card).toContainText("Detected");
    await expect(card).toContainText("Instances: 1");
  });
});

test.describe("with a saved selection that is no longer registered", () => {
  test.use({ appSettings: { selected_game: "removed-game" } });

  test("the detected game loads", async ({ app }) => {
    await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
    await expect(button(app.page, /^Instance$/)).toContainText("Default");
  });
});
