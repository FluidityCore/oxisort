import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { button, listIds } from "./ui";

test.use({
  rentry:
    "# RimWorld mod list\n1. Core {packageid: ludeon.rimworld}\n2. Gone {packageid: test.mod.gone}",
  collections: [{ id: "9000", children: ["4001", "4002"] }],
});

async function openImport(app: { page: import("@playwright/test").Page }, link: string) {
  await button(app.page, "More list actions").click();
  await app.page.getByRole("menuitem", { name: "Import from link…" }).click();
  await app.page.getByRole("textbox", { name: "List link" }).fill(link);
  await app.page
    .getByRole("dialog", { name: "Import from link" })
    .getByRole("button", { name: "Import" })
    .click();
}

test("imports a Rentry list and reports a missing mod", async ({ app }) => {
  await openImport(app, "https://rentry.co/example");
  await expect.poll(() => listIds(app.page, "active")).toEqual(["ludeon.rimworld"]);
  await expect(app.page.getByText("aren't installed: test.mod.gone")).toBeVisible();
});

test("imports a Workshop collection using catalog ids", async ({ app }) => {
  const dir = join(app.sandbox.configDir, "rimworld");
  await mkdir(dir, { recursive: true });
  await writeFile(
    join(dir, "catalog.json"),
    JSON.stringify({
      version: 1,
      database: {
        "4001": { name: "Odd Case", packageId: "test.mod.oddcase" },
        "4002": { name: "Gone", packageId: "test.mod.gone" },
      },
    }),
  );
  await openImport(app, "9000");
  await expect.poll(() => listIds(app.page, "active")).toEqual(["test.mod.oddcase"]);
  await expect(app.page.getByText("aren't installed: test.mod.gone")).toBeVisible();
});

test("shares the report on Rentry and shows the URL and edit code", async ({ app }) => {
  await button(app.page, "More list actions").click();
  await app.page.getByRole("menuitem", { name: "Share on Rentry" }).click();
  const dialog = app.page.getByRole("dialog", { name: "Shared on Rentry" });
  await expect(dialog.getByTestId("shared-rentry-url")).toHaveText("https://rentry.co/shared");
  await expect(dialog.getByText("Edit code: edit-123")).toBeVisible();
  expect(app.rentryServer?.uploads[0]).toContain("{packageid: ludeon.rimworld}");
});
