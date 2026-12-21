import { expect, test, type App } from "./app";
import { chooseMenuItem, issuesToggle, listIds } from "./ui";

const USER_DIR = "home/Zomboid";
const WORKSHOP = "steam-library/steamapps/workshop";
const ACTIVE = ["TestPzWs", "TestPzNew", "ZombieBuddy", "TestPzJava"];
/** When the fixture's copy of item 1000000010 was downloaded, and a newer one on Steam. */
const DOWNLOADED = 1_700_000_000;
const NEWER = 1_800_000_000;

/**
 * A Project Zomboid install next to RimWorld: a Workshop mod with a newer version on Steam,
 * a mod for a newer game, ZombieBuddy without its agent in the game folder, a Java mod nobody
 * approved, and a Workshop item with two mods.
 */
const ZOMBOID_FILES = {
  "steam-library/steamapps/common/ProjectZomboid/media/lua/shared/readme.txt":
    "Fake game folder.\n",
  [`${USER_DIR}/version.txt`]: "42.21.0 e2e\n",
  [`${WORKSHOP}/content/108600/1000000010/mods/TestPzWs/42/mod.info`]:
    "name=Test PZ Workshop\nid=TestPzWs\n",
  [`${USER_DIR}/mods/TestPzNew/42/mod.info`]: "name=Test PZ New\nid=TestPzNew\nversionMin=42.30\n",
  [`${USER_DIR}/mods/ZombieBuddy/42/mod.info`]:
    "name=ZombieBuddy\nid=ZombieBuddy\njavaJarFile=media/java/client/ZombieBuddy.jar\n",
  [`${USER_DIR}/mods/ZombieBuddy/42/media/java/client/ZombieBuddy.jar`]: "fake agent",
  [`${USER_DIR}/mods/TestPzJava/42/mod.info`]:
    "name=Test PZ Java\nid=TestPzJava\njavaJarFile=media/java/client/TestJava.jar\n",
  [`${USER_DIR}/mods/TestPzJava/42/media/java/client/TestJava.jar`]: "fake jar",
  [`${WORKSHOP}/content/108600/1000000011/mods/TestPzMultiA/42/mod.info`]:
    "name=Test PZ Multi A\nid=TestPzMultiA\n",
  [`${WORKSHOP}/content/108600/1000000011/mods/TestPzMultiB/42/mod.info`]:
    "name=Test PZ Multi B\nid=TestPzMultiB\n",
  [`${WORKSHOP}/appworkshop_108600.acf`]: `"AppWorkshop"\n{\n\t"appid"\t\t"108600"\n\t"WorkshopItemsInstalled"\n\t{\n\t\t"1000000010"\n\t\t{\n\t\t\t"timeupdated"\t\t"${DOWNLOADED}"\n\t\t}\n\t}\n}\n`,
  [`${USER_DIR}/mods/default.txt`]: `VERSION = 1,\n\nmods\n{\n${ACTIVE.map((id) => `    mod = ${id},\n`).join("")}}\n`,
};

test.use({
  seedFiles: ZOMBOID_FILES,
  steam: { items: [{ id: "1000000010", title: "Test PZ Workshop", time_updated: NEWER }] },
});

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
  await expect.poll(() => listIds(page, "active")).toEqual(ACTIVE);
}

test("the issues name a mod outside its version range and ZombieBuddy's problems", async ({
  app,
}) => {
  const page = app.page;
  await openZomboid(app);
  await issuesToggle(page).click();

  await expect(
    page.getByText("The game won't load it: its version range leaves out 42.21.0"),
  ).toBeVisible();
  await expect(
    page.getByText(
      "ZombieBuddy isn't installed in the game folder (ZombieBuddy.jar, zbNative.dll missing), so Java mods won't load. Run ZombieBuddy's installer.",
    ),
  ).toBeVisible();
  await expect(
    page.getByText(
      "ZombieBuddy hasn't approved this mod's Java code (42/media/java/client/TestJava.jar): the game will stop at its approval dialog.",
    ),
  ).toBeVisible();
});

test("a Workshop item with two mods lists both under its id", async ({ app }) => {
  const page = app.page;
  await openZomboid(app);
  const inactive = page.getByTestId("inactive-list");
  await inactive.getByLabel("Search in").selectOption("workshopId");
  await inactive.getByPlaceholder("Search…").fill("1000000011");
  await expect.poll(() => listIds(page, "inactive")).toEqual(["TestPzMultiA", "TestPzMultiB"]);
});

test("Check for updates lists the Workshop mod that changed on Steam", async ({ app }) => {
  const page = app.page;
  await openZomboid(app);
  await chooseMenuItem(page, "Mods", "Check for mod updates");
  const entries = page.getByRole("dialog", { name: "Updates" }).getByTestId("update-entry");
  await expect(entries).toHaveCount(1);
  await expect(entries).toContainText("Test PZ Workshop");
});
