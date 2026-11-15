import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "./app";
import { button, listIds, modRow } from "./ui";

const USER_DIR = "home/Zomboid";

/** A Project Zomboid install next to RimWorld: two Build 42 mods, only the first active. */
const ZOMBOID_FILES = {
  "steam-library/steamapps/common/ProjectZomboid/media/lua/shared/readme.txt":
    "Fake game folder.\n",
  [`${USER_DIR}/version.txt`]: "42.21.0 e2e\n",
  [`${USER_DIR}/mods/TestPzA/42/mod.info`]: "name=Test PZ A\nid=TestPzA\n",
  [`${USER_DIR}/mods/TestPzB/42/mod.info`]: "name=Test PZ B\nid=TestPzB\nrequire=\\TestPzA\n",
  [`${USER_DIR}/mods/default.txt`]:
    "VERSION = 1,\n\nmods\n{\n    mod = TestPzA,\n}\n\nmaps\n{\n    map = Muldraugh, KY,\n}\n",
};

test.use({ seedFiles: ZOMBOID_FILES });

test("Project Zomboid opens from the games screen and saves default.txt", async ({ app }) => {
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

  await expect.poll(() => listIds(page, "active")).toEqual(["TestPzA"]);
  await expect.poll(() => listIds(page, "inactive")).toEqual(["TestPzB"]);
  await modRow(page, "inactive", "TestPzB").dblclick();
  await expect.poll(() => listIds(page, "active")).toEqual(["TestPzA", "TestPzB"]);
  await button(page, "Save").click();

  const defaultTxt = join(app.sandbox.root, USER_DIR, "mods", "default.txt");
  await expect
    .poll(() => readFile(defaultTxt, "utf8"))
    .toBe(
      "VERSION = 1,\n\nmods\n{\n    mod = TestPzA,\n    mod = TestPzB,\n}\n\nmaps\n{\n    map = Muldraugh, KY,\n}\n",
    );
});
