import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE } from "./sandbox";
import { dragTo, listIds, modRow } from "./ui";

const [CORE, LOCAL, WORKSHOP, BIOTECH] = INITIAL_ACTIVE;

/** Selects `ids` of a list: the first with a plain click, the rest with Ctrl. */
async function select(app: App, list: "active" | "inactive", ids: string[]) {
  for (const [index, id] of ids.entries()) {
    await modRow(app.page, list, id).click({ modifiers: index === 0 ? [] : ["Control"] });
  }
}

test("dragging one of three selected mods moves them together, in order", async ({ app }) => {
  await select(app, "active", [CORE, WORKSHOP, BIOTECH]);
  await dragTo(app.page, modRow(app.page, "active", BIOTECH), modRow(app.page, "active", LOCAL));
  await expect.poll(() => listIds(app.page, "active")).toEqual([CORE, WORKSHOP, BIOTECH, LOCAL]);
});

test("dragging an unselected mod moves only that mod", async ({ app }) => {
  await select(app, "active", [CORE, LOCAL]);
  await dragTo(app.page, modRow(app.page, "active", BIOTECH), modRow(app.page, "active", CORE));
  await expect.poll(() => listIds(app.page, "active")).toEqual([BIOTECH, CORE, LOCAL, WORKSHOP]);
});

test("dragging selected active mods to the inactive list deactivates them all", async ({ app }) => {
  await select(app, "active", [LOCAL, WORKSHOP]);
  await dragTo(
    app.page,
    modRow(app.page, "active", LOCAL),
    app.page.getByTestId("inactive-list"),
    "bottom",
  );
  await expect.poll(() => listIds(app.page, "active")).toEqual([CORE, BIOTECH]);
  await expect(modRow(app.page, "inactive", LOCAL)).toBeVisible();
  await expect(modRow(app.page, "inactive", WORKSHOP)).toBeVisible();
});

test("dragging selected inactive mods into the active list lands them at the drop position", async ({
  app,
}) => {
  await select(app, "active", [LOCAL, WORKSHOP]);
  await dragTo(
    app.page,
    modRow(app.page, "active", LOCAL),
    app.page.getByTestId("inactive-list"),
    "bottom",
  );
  await expect.poll(() => listIds(app.page, "active")).toEqual([CORE, BIOTECH]);

  const inactive = await listIds(app.page, "inactive");
  const moved = inactive.filter((id) => id === LOCAL || id === WORKSHOP);
  await select(app, "inactive", [LOCAL, WORKSHOP]);
  await dragTo(
    app.page,
    modRow(app.page, "inactive", WORKSHOP),
    modRow(app.page, "active", BIOTECH),
  );
  await expect.poll(() => listIds(app.page, "active")).toEqual([CORE, ...moved, BIOTECH]);
  await expect
    .poll(() => listIds(app.page, "inactive"))
    .toEqual(inactive.filter((id) => !moved.includes(id)));
});
