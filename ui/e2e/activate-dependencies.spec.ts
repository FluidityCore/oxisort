import { writeFile } from "node:fs/promises";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, addMod, modsConfigXml } from "./sandbox";
import { button, chooseMenuItem, issuesToggle, listIds } from "./ui";

/** An active mod requires an inactive one, which requires another inactive one. */
async function withDependencyChain(app: App) {
  const chain = [
    { folder: "chain-a", name: "Chain A", dependency: "test.mod.chain-b" },
    { folder: "chain-b", name: "Chain B", dependency: "test.mod.chain-c" },
    { folder: "chain-c", name: "Chain C", dependency: undefined },
  ];
  for (const { folder, name, dependency } of chain) {
    await addMod(app.sandbox, folder, { name, packageId: `test.mod.${folder}`, dependency });
  }
  await writeFile(
    app.sandbox.modsConfigPath,
    modsConfigXml([...INITIAL_ACTIVE, "test.mod.chain-a"]),
    "utf8",
  );
  await button(app.page, "Rescan").click();
  await expect(button(app.page, "Activate dependencies")).toBeVisible();
}

test("the button is only there when an inactive dependency is needed", async ({ app }) => {
  await expect(button(app.page, "Activate dependencies")).toHaveCount(0);
});

test("activating dependencies adds the whole chain and clears the errors", async ({ app }) => {
  await withDependencyChain(app);
  await expect(issuesToggle(app.page)).toContainText("1 errors");

  await button(app.page, "Activate dependencies").click();

  await expect(app.page.getByText("Activated 2 dependencies")).toBeVisible();
  expect((await listIds(app.page, "active")).slice(-3)).toEqual([
    "test.mod.chain-a",
    "test.mod.chain-b",
    "test.mod.chain-c",
  ]);
  expect(await listIds(app.page, "inactive")).not.toContain("test.mod.chain-b");
  await expect(app.page.getByLabel("Unsaved changes")).toBeVisible();
  await expect(issuesToggle(app.page)).toContainText("0 errors");
  await expect(button(app.page, "Activate dependencies")).toHaveCount(0);
});

test("the toast's Sort action sorts the list with the new mods", async ({ app }) => {
  await withDependencyChain(app);
  await button(app.page, "Activate dependencies").click();
  await app.page.getByRole("button", { name: "Sort", exact: true }).last().click();

  await expect(app.page.getByText("Mods sorted")).toBeVisible();
  const active = await listIds(app.page, "active");
  const position = (id: string) => active.indexOf(`test.mod.${id}`);
  expect(position("chain-c")).toBeLessThan(position("chain-b"));
  expect(position("chain-b")).toBeLessThan(position("chain-a"));
});

test("the Mods menu activates them too", async ({ app }) => {
  await withDependencyChain(app);

  await chooseMenuItem(app.page, "Mods", "Activate dependencies");

  await expect(app.page.getByText("Activated 2 dependencies")).toBeVisible();
  await expect(issuesToggle(app.page)).toContainText("0 errors");
});

test("the Mods menu says when there is nothing to activate", async ({ app }) => {
  await chooseMenuItem(app.page, "Mods", "Activate dependencies");

  await expect(app.page.getByText("No inactive dependencies to activate")).toBeVisible();
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});
