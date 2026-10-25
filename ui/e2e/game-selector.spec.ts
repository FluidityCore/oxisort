import { expect, test } from "./app";
import { button } from "./ui";

test.describe("with a single registered game", () => {
  test("the selector isn't shown and the game loads", async ({ app }) => {
    await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
    await expect(button(app.page, /^Game$/)).toHaveCount(0);
  });
});

test.describe("with a saved selection that is no longer registered", () => {
  test.use({ appSettings: { selected_game: "removed-game" } });

  test("the default game loads", async ({ app }) => {
    await expect(app.page.getByRole("banner")).toContainText(app.sandbox.gameDir);
    await expect(button(app.page, /^Game$/)).toHaveCount(0);
  });
});
