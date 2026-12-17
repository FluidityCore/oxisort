import { execFile } from "node:child_process";
import { access, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { expect, test, type App } from "./app";
import { CLI_EXE } from "./paths";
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

/**
 * Node standing in for RimWorld with Agent Bridge, played by Oxisort: like the game it starts a
 * new Player.log each time, with an exception only when it continues a save. It serves the
 * commands a test inside a game asks for, writes the save into its -savedatafolder, and quits
 * after answering `quit`. With FAKE_TICK_STOP set, a window cuts its ticks short. It notes each
 * command but `state` in `fake-commands.txt`.
 */
const FAKE_WORLD =
  "const fs=require('fs'),p=require('path'),n=String.fromCharCode(10);" +
  "const home=process.env.OXISORT_HOME;" +
  "const dir=p.join(home,'AppData','LocalLow','Ludeon Studios','RimWorld by Ludeon Studios');" +
  "const log=p.join(dir,'Player.log');" +
  "if(fs.existsSync(log))fs.renameSync(log,p.join(dir,'Player-prev.log'));" +
  "const data=process.argv.find((a)=>a.startsWith('-savedatafolder=')).slice(16);" +
  "const saves=p.join(data,'Saves'),descriptor=process.env.RWB_DESCRIPTOR;" +
  "const saved=(name)=>p.join(saves,name+'.rws');" +
  "const error=fs.existsSync(saved('OxisortTest'))?'Exception ticking TestThing: NullReferenceException'+n:'';" +
  "fs.writeFileSync(log,'Initialized engine version: 6000.0.0f1'+n+error);" +
  "const ids=[...fs.readFileSync(p.join(data,'Config','ModsConfig.xml'),'utf8')" +
  ".matchAll(new RegExp('<li>([^<]+)</li>','g'))].map((m)=>m[1]);" +
  "const replies={state:()=>({programState:'Entry'}),mods:()=>ids.map((id)=>({id}))," +
  "quicktest:()=>({map:0})," +
  "tick:(q)=>process.env.FAKE_TICK_STOP?{tick:1200,ran:1200,stop:'blocked-by-window'}:{tick:q.n+328,ran:q.n}," +
  "save:(q)=>{fs.mkdirSync(saves,{recursive:true});fs.writeFileSync(saved(q.name),'colony');return {saved:q.name}}," +
  "load:(q)=>fs.existsSync(saved(q.name))?{loaded:q.name,tick:2828}:{done:false,blocked:'mod-mismatch'}," +
  "quit:()=>{setTimeout(()=>{fs.rmSync(descriptor,{force:true});process.exit(0)},100);return 'quitting'}};" +
  "const server=require('http').createServer((q,r)=>{let body='';q.on('data',(c)=>body+=c);q.on('end',()=>{" +
  "const ask=JSON.parse(body);if(ask.cmd!=='state')fs.appendFileSync(p.join(home,'fake-commands.txt'),ask.cmd+n);" +
  "r.statusCode=q.headers['x-token']==='t0k'?200:401;" +
  "r.end(JSON.stringify({ok:true,result:replies[ask.cmd](ask)}));});});" +
  "server.listen(0,'127.0.0.1',()=>fs.writeFileSync(descriptor,JSON.stringify({port:server.address().port,token:'t0k'})));" +
  "for(const signal of ['SIGHUP','SIGINT','SIGTERM','SIGBREAK'])process.on(signal,()=>process.exit(0));" +
  "setInterval(()=>{},1000);setTimeout(()=>process.exit(1),120000);";

/** Makes the game's executable exist and puts `script` (`FAKE_GAME` by default) in front of it. */
async function withFakeGame(app: App, script = FAKE_GAME): Promise<void> {
  await writeFile(join(app.sandbox.gameDir, "RimWorldWin64.exe"), "");
  const settings = join(app.sandbox.configDir, "rimworld", "settings.json");
  const saved = JSON.parse(await readFile(settings, "utf8")) as object;
  const launchArgs = `"${process.execPath}" -e "${script}" %command%`;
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

type Round = {
  outcome: string;
  errors: { text: string }[];
  log: string;
  played_seconds: number | null;
  failed_step?: { request: string; reply: string | null };
};

/** Runs `oxisort-cli list test --world` for RimWorld, with `env` added, and parses its report. */
async function testInsideAGame(
  app: App,
  env: Record<string, string> = {},
): Promise<{ new_game: Round; continue_game: Round | null }> {
  const { stdout } = await promisify(execFile)(CLI_EXE, ["list", "test", "--world"], {
    env: {
      ...process.env,
      OXISORT_CONFIG_DIR: app.sandbox.configDir,
      OXISORT_HOME: app.sandbox.homeDir,
      OXISORT_STEAM_ROOT: join(app.sandbox.root, "steam-library"),
      ...env,
    },
  });
  return JSON.parse(stdout) as { new_game: Round; continue_game: Round | null };
}

const fakeCommands = async (app: App) =>
  (await readFile(join(app.sandbox.homeDir, "fake-commands.txt"), "utf8")).trim().split("\n");

test.describe("inside a game, with Agent Bridge installed", () => {
  test.use({ seedFiles: { [BRIDGE_FILE]: BRIDGE_ABOUT } });

  test("the CLI makes a colony, plays and saves it, then loads and plays it again", async ({
    app,
  }) => {
    test.setTimeout(120_000);
    await withFakeGame(app, FAKE_WORLD);
    const report = await testInsideAGame(app);

    expect(report.new_game).toMatchObject({ outcome: "loaded", errors: [] });
    expect(report.continue_game?.outcome).toBe("loaded");
    expect(report.continue_game?.errors.map((error) => error.text).join()).toContain(
      "Exception ticking TestThing",
    );
    for (const round of [report.new_game, report.continue_game]) {
      expect(round?.played_seconds).toBeGreaterThanOrEqual(0);
      expect(round).not.toHaveProperty("failed_step");
    }
    expect(await fakeCommands(app)).toEqual([
      ...["mods", "quicktest", "tick", "save", "quit"],
      ...["mods", "load", "tick", "quit"],
    ]);
    // Each round keeps its own copy of the game's log in the test folder.
    const folder = join(app.sandbox.configDir, "rimworld", "list-test");
    expect(report.new_game.log).toBe(join(folder, "new_game-Player.log"));
    expect(await readFile(report.new_game.log, "utf8")).not.toContain("Exception");
    expect(await readFile(report.continue_game?.log ?? "", "utf8")).toContain("Exception");

    // Dev mode, and Agent Bridge's telemetry declined, only in the test folder.
    const prefs = await readFile(join(folder, "Config", "Prefs.xml"), "utf8");
    expect(prefs).toContain("<devMode>True</devMode>");
    expect(prefs).toContain("<runInBackground>True</runInBackground>");
    const bridge = join("Config", "Mod_agent-bridge_AgentBridgeMod.xml");
    expect(await readFile(join(folder, bridge), "utf8")).toContain("<telemetry>False</telemetry>");
    const userConfig = app.sandbox.configFolder;
    expect(await readFile(join(userConfig, "Prefs.xml"), "utf8")).toBe("<settings />");
    await expect(access(join(userConfig, "Mod_agent-bridge_AgentBridgeMod.xml"))).rejects.toThrow();
    await expect(access(join(app.sandbox.logDir, "Saves"))).rejects.toThrow();
    expect(activeIds(await readFile(app.sandbox.modsConfigPath, "utf8"))).toEqual(INITIAL_ACTIVE);
  });

  test("ticks cut short end the round there, with Agent Bridge's reply", async ({ app }) => {
    test.setTimeout(120_000);
    await withFakeGame(app, FAKE_WORLD);
    const report = await testInsideAGame(app, { FAKE_TICK_STOP: "1" });

    expect(report.new_game.outcome).toBe("blocked");
    expect(report.new_game.failed_step?.request).toContain('"cmd":"tick"');
    expect(report.new_game.failed_step?.reply).toContain("blocked-by-window");
    expect(report.continue_game).toBeNull();
    expect(await fakeCommands(app)).toEqual(["mods", "quicktest", "tick"]);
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
