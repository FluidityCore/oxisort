import { execFile } from "node:child_process";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { expect, test, type App } from "./app";
import { CLI_EXE } from "./paths";

const USER_LIST = "home/Zomboid/mods/default.txt";

/** A Project Zomboid install with a local and a Workshop mod active. */
const ZOMBOID_FILES = {
  "steam-library/steamapps/common/ProjectZomboid/media/lua/shared/readme.txt":
    "Fake game folder.\n",
  "steam-library/steamapps/workshop/content/108600/1000000010/mods/TestPzWs/42/mod.info":
    "name=Test PZ Workshop\nid=TestPzWs\njavaJarFile=media/java/TestPzWs.jar\n",
  // A JAR nobody approved, so ZombieBuddy would ask about it.
  "steam-library/steamapps/workshop/content/108600/1000000010/mods/TestPzWs/42/media/java/TestPzWs.jar":
    "fake jar",
  // ZombieBuddy set up: the test runs it so it skips the JARs nobody approved.
  "steam-library/steamapps/common/ProjectZomboid/ProjectZomboid64.json":
    '{"vmArgs": ["-agentlib:zbNative"]}',
  "steam-library/steamapps/common/ProjectZomboid/ZombieBuddy.jar": "fake agent",
  "steam-library/steamapps/common/ProjectZomboid/zbNative.dll": "fake agent",
  "home/Zomboid/version.txt": "42.23.0 e2e\n",
  "home/Zomboid/mods/TestPzA/42/mod.info": "name=Test PZ A\nid=TestPzA\n",
  "home/Zomboid/mods/TestPzSigned/42/mod.info":
    "name=Test PZ Signed\nid=TestPzSigned\njavaJarFile=media/java/TestPzSigned.jar\n",
  "home/Zomboid/mods/TestPzSigned/42/media/java/TestPzSigned.jar": "fake signed jar",
  // Signed by an author the user trusts: ZombieBuddy runs it without asking, but skips it too
  // when the test runs it so it skips TestPzWs.
  "home/Zomboid/mods/TestPzSigned/42/media/java/TestPzSigned.jar.zbs":
    "ZBS\nSteamID64:76561199000000001\nSignature:00ff\n",
  "home/.zombie_buddy/config.json": '{"trusted_authors": [76561199000000001]}',
  [USER_LIST]:
    "VERSION = 1,\n\nmods\n{\n    mod = TestPzA,\n    mod = TestPzWs,\n    mod = TestPzSigned,\n}\n\nmaps\n{\n}\n",
};

test.use({ seedFiles: ZOMBOID_FILES });

/** Puts Node in the game's place, running `script` with the arguments Oxisort adds. */
async function installFakeGame(app: App, script: string): Promise<void> {
  const gameDir = join(app.sandbox.root, "steam-library/steamapps/common/ProjectZomboid");
  await copyFile(process.execPath, join(gameDir, "ProjectZomboid64.exe"));
  const configDir = join(app.sandbox.configDir, "zomboid");
  await mkdir(configDir, { recursive: true });
  const settings = { launch_args: `-e "${script}" --` };
  await writeFile(join(configDir, "settings.json"), JSON.stringify(settings));
}

/**
 * Node standing in for a game whose probe mod enters a game: its first start saves one, and the
 * next continues it if the folder still has it, with a Lua error the first one didn't have. Each
 * leaves the notes the probe writes; the mod that only opens the menu gets none.
 */
const FAKE_WORLD =
  "const fs=require('fs'),p=require('path'),n=String.fromCharCode(10);" +
  "const dir=process.argv.find((a)=>a.startsWith('-cachedir=')).slice(10);" +
  "const lua=p.join(dir,'mods','OxiAgentBridge','42','media','lua','client','OxiAgentBridgeWorld.lua');" +
  "const storage=p.join(dir,'mod_storage','oxiagentbridge'),save=p.join(dir,'Saves','Sandbox','OxisortTest');" +
  "const round=fs.existsSync(p.join(storage,'oxi_agent_bridge_new_ready.txt'))?'continue':'new';" +
  "const log=['LOG  : Mod          f:0> loading TestPzA','LOG  : Mod          f:0> loading TestPzSigned'];" +
  "if((process.env.JAVA_TOOL_OPTIONS||'').startsWith('-agentlib:zbNative=policy=deny-new'))" +
  "log.push('LOG  : General      f:0> [ZB] [?] Blocking Java mod by policy=deny-new: TestPzWs (TestPzWs.jar)'," +
  "'LOG  : General      f:0> [ZB] [?] Blocking Java mod by policy=deny-new: TestPzSigned (TestPzSigned.jar)');" +
  "if(round==='continue')log.push('ERROR: General      f:0> Lua((MOD:Test PZ A)).TestShared.lua> Exception thrown');" +
  "fs.writeFileSync(p.join(dir,'console.txt'),log.join(n)+n);" +
  "const note=(m)=>fs.writeFileSync(p.join(storage,'oxi_agent_bridge_'+round+'_'+m+'.txt'),m);" +
  "if(fs.existsSync(lua)&&(round==='new'||fs.existsSync(save))){" +
  "fs.mkdirSync(storage,{recursive:true});fs.mkdirSync(save,{recursive:true});" +
  "note('asked');setTimeout(()=>{note('entered');setTimeout(()=>note('ready'),1100)},1100)}";

type Round = {
  outcome: string;
  mods_with_errors: { id: string; errors: number }[];
  not_loaded: string[];
  not_approved: string[];
  skipped: string[];
  log: string;
  played_seconds: number | null;
};

test("the CLI tests the list in a new game, then continues it in the same folder", async ({
  app,
}) => {
  await installFakeGame(app, FAKE_WORLD);
  const { stdout } = await promisify(execFile)(
    CLI_EXE,
    ["--game", "zomboid", "list", "test", "--world"],
    {
      env: {
        ...process.env,
        OXISORT_CONFIG_DIR: app.sandbox.configDir,
        OXISORT_HOME: app.sandbox.homeDir,
        OXISORT_STEAM_ROOT: join(app.sandbox.root, "steam-library"),
      },
    },
  );
  const report = JSON.parse(stdout) as { new_game: Round; continue_game: Round | null };
  expect(report.new_game).toMatchObject({
    outcome: "loaded",
    mods_with_errors: [],
    not_loaded: ["TestPzWs"],
    not_approved: ["TestPzWs"],
    skipped: ["TestPzSigned"],
  });
  expect(report.continue_game).toMatchObject({
    outcome: "loaded",
    mods_with_errors: [{ id: "TestPzA", errors: 1 }],
  });
  expect(report.new_game.played_seconds).toBeGreaterThanOrEqual(1);
  expect(report.continue_game?.played_seconds).toBeGreaterThanOrEqual(1);
  expect(await readFile(report.new_game.log, "utf8")).not.toContain("ERROR");
  expect(await readFile(report.continue_game?.log ?? "", "utf8")).toContain("ERROR");

  const userList = await readFile(join(app.sandbox.root, USER_LIST), "utf8");
  expect(userList).not.toContain("OxiAgentBridge");
});
