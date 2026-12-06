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
 * new one in the shared log folder (not in its -savedatafolder), records its arguments, the list
 * it was given and where Agent Bridge's descriptor goes, then logs an exception and Agent Bridge's
 * line. Like Agent Bridge it serves `state` on a local port written to that descriptor, and says
 * it is loading for two seconds; its `mods` names every mod of its list but test.mod.workshop, as
 * the game does with a mod it can't find. It runs until it is asked to close.
 */
const FAKE_GAME =
  "const fs=require('fs'),p=require('path'),n=String.fromCharCode(10);" +
  "const home=process.env.OXISORT_HOME;" +
  "const dir=p.join(home,'AppData','LocalLow','Ludeon Studios','RimWorld by Ludeon Studios');" +
  "const log=p.join(dir,'Player.log');" +
  "if(fs.existsSync(log))fs.renameSync(log,p.join(dir,'Player-prev.log'));" +
  "const data=process.argv.find((a)=>a.startsWith('-savedatafolder=')).slice(16);" +
  "const descriptor=process.env.RWB_DESCRIPTOR;" +
  "fs.writeFileSync(p.join(home,'fake-run.json'),JSON.stringify({args:process.argv.slice(1),descriptor," +
  "config:fs.readFileSync(p.join(data,'Config','ModsConfig.xml'),'utf8')}));" +
  "fs.writeFileSync(log,'Initialized engine version: 6000.0.0f1'+n+'NullReferenceException: Object reference not set to an instance of an object'+n);" +
  "fs.appendFileSync(log,'[AgentBridge] 1.1.11: 112 commands, listening on 127.0.0.1:8765'+n);" +
  "const ids=[...fs.readFileSync(p.join(data,'Config','ModsConfig.xml'),'utf8')" +
  ".matchAll(new RegExp('<li>([^<]+)</li>','g'))].map((m)=>m[1]).filter((id)=>id!=='test.mod.workshop');" +
  "const start=Date.now();" +
  "const server=require('http').createServer((q,r)=>{let body='';q.on('data',(c)=>body+=c);q.on('end',()=>{" +
  "r.statusCode=q.headers['x-token']==='t0k'?200:401;" +
  "const state=Date.now()-start>2000?{programState:'Entry'}:{programState:'Entry',loading:true};" +
  "const result=body.includes('mods')?ids.map((id)=>({id})):state;" +
  "r.end(JSON.stringify({ok:true,result}));});});" +
  "server.listen(0,'127.0.0.1',()=>fs.writeFileSync(descriptor,JSON.stringify({port:server.address().port,token:'t0k'})));" +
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

  test("testing the list waits for Agent Bridge to say the game loaded and closes the game", async ({
    app,
  }) => {
    test.setTimeout(120_000);
    await withFakeGame(app);

    await chooseMenuItem(app.page, "Mods", "Test the list…");
    const report = app.page.getByTestId("list-test");
    await expect(report).toHaveAttribute("data-outcome", "loaded", { timeout: 60_000 });
    await expect(report).toContainText("NullReferenceException");
    await expect(report).toContainText("Player.log");
    // Agent Bridge names the mods the game runs: the one it couldn't find is reported.
    const missing = report.getByTestId("list-test-missing").locator("li");
    await expect(missing).toHaveCount(1);
    await expect(missing).toHaveAttribute("data-mod", "test.mod.workshop");

    const run = JSON.parse(await readFile(fakeRan(app), "utf8")) as {
      args: string[];
      descriptor: string;
      config: string;
    };
    const folder = run.args.find((arg) => arg.startsWith("-savedatafolder="))?.slice(16);
    expect(folder).toBeTruthy();
    // Agent Bridge's descriptor goes to the test folder, not the one the user's own game uses.
    expect(run.descriptor.startsWith(folder ?? "?")).toBe(true);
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
