import { access, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { INITIAL_ACTIVE, activeIds } from "./sandbox";
import { chooseMenuItem } from "./ui";

const BRIDGE_ID = "akseleron.agentbridge";
const BRIDGE_ABOUT = `<ModMetaData><packageId>${BRIDGE_ID}</packageId><name>Agent Bridge</name></ModMetaData>`;
const BRIDGE_FILE = "steam-library/steamapps/common/RimWorld/Mods/agent-bridge/About/About.xml";

/**
 * Node standing in for RimWorld: like the game it moves the old Player.log aside and starts a
 * new one in the shared log folder (not in its -savedatafolder), records its arguments and the
 * list it was given, then logs an exception and, a second later, Agent Bridge's line. It runs
 * until it is asked to close.
 */
const FAKE_GAME =
  "const fs=require('fs'),p=require('path'),n=String.fromCharCode(10);" +
  "const home=process.env.OXISORT_HOME;" +
  "const dir=p.join(home,'AppData','LocalLow','Ludeon Studios','RimWorld by Ludeon Studios');" +
  "const log=p.join(dir,'Player.log');" +
  "if(fs.existsSync(log))fs.renameSync(log,p.join(dir,'Player-prev.log'));" +
  "const data=process.argv.find((a)=>a.startsWith('-savedatafolder=')).slice(16);" +
  "fs.writeFileSync(p.join(home,'fake-run.json'),JSON.stringify({args:process.argv.slice(1)," +
  "config:fs.readFileSync(p.join(data,'Config','ModsConfig.xml'),'utf8')}));" +
  "fs.writeFileSync(log,'Initialized engine version: 6000.0.0f1'+n+'NullReferenceException: Object reference not set to an instance of an object'+n);" +
  "setTimeout(()=>fs.appendFileSync(log,'[AgentBridge] 1.2.0: 54 commands registered, listening on 127.0.0.1:41999'+n),1000);" +
  "for(const signal of ['SIGHUP','SIGINT','SIGTERM','SIGBREAK'])process.on(signal,()=>process.exit(0));" +
  "setInterval(()=>{},1000);setTimeout(()=>process.exit(1),120000);";

/** Makes the game's executable exist and puts `FAKE_GAME` in front of it. */
async function withFakeGame(app: App): Promise<void> {
  await writeFile(join(app.sandbox.gameDir, "RimWorldWin64.exe"), "");
  const settings = join(app.sandbox.configDir, "rimworld", "settings.json");
  const saved = JSON.parse(await readFile(settings, "utf8")) as object;
  const launchArgs = `"${process.execPath}" -e "${FAKE_GAME}" %command%`;
  await writeFile(settings, JSON.stringify({ ...saved, launch_args: launchArgs }));
}

const fakeRan = (app: App) => join(app.sandbox.homeDir, "fake-run.json");

test.describe("with Agent Bridge installed", () => {
  test.use({ seedFiles: { [BRIDGE_FILE]: BRIDGE_ABOUT } });

  test("testing the list waits for Agent Bridge in the shared Player.log and closes the game", async ({
    app,
  }) => {
    test.setTimeout(120_000);
    await withFakeGame(app);

    await chooseMenuItem(app.page, "Mods", "Test the list…");
    const report = app.page.getByTestId("list-test");
    await expect(report).toHaveAttribute("data-outcome", "loaded", { timeout: 60_000 });
    await expect(report).toContainText("NullReferenceException");
    await expect(report).toContainText("Player.log");
    // The game can't say which mods it loaded, so none is reported as not loaded.
    await expect(report.getByTestId("list-test-missing")).toHaveCount(0);

    const run = JSON.parse(await readFile(fakeRan(app), "utf8")) as {
      args: string[];
      config: string;
    };
    expect(run.args.some((arg) => arg.startsWith("-savedatafolder="))).toBe(true);
    expect(activeIds(run.config)).toEqual([...INITIAL_ACTIVE, BRIDGE_ID]);
    // The user's own list stays as it was.
    expect(activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"))).toEqual(INITIAL_ACTIVE);
  });
});

test.describe("without Agent Bridge", () => {
  test("says it is needed instead of opening the game", async ({ app }) => {
    await withFakeGame(app);

    await chooseMenuItem(app.page, "Mods", "Test the list…");
    const dialog = app.page.getByRole("dialog");
    await expect(dialog).toContainText(`you need the mod ${BRIDGE_ID} installed`);
    await expect(app.page.getByTestId("list-test")).toHaveCount(0);
    await expect(access(fakeRan(app))).rejects.toThrow();
  });
});
