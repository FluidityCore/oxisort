import { execFile } from "node:child_process";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { expect, test, type App } from "./app";
import { CLI_EXE } from "./paths";

const USER_LIST = "home/Zomboid/mods/default.txt";
const USER_OPTIONS = "home/Zomboid/options.ini";

/** A Project Zomboid install with one mod active and another installed. */
const ZOMBOID_FILES = {
  "steam-library/steamapps/common/ProjectZomboid/media/lua/shared/readme.txt":
    "Fake game folder.\n",
  "home/Zomboid/version.txt": "42.23.0 e2e\n",
  "home/Zomboid/mods/TestPzA/42/mod.info": "name=Test PZ A\nid=TestPzA\n",
  "home/Zomboid/mods/TestPzB/42/mod.info": "name=Test PZ B\nid=TestPzB\n",
  [USER_LIST]: "VERSION = 1,\n\nmods\n{\n    mod = TestPzA,\n}\n\nmaps\n{\n}\n",
  [USER_OPTIONS]: "version=8\nlightFPS=15\nvsync=true\n",
};

test.use({ seedFiles: ZOMBOID_FILES });

/**
 * Node standing in for a game that measures itself: frames take 10 ms, or 5 ms with TestPzB in the
 * list, and one more with another `lightFPS`. It refuses to start where an earlier run left its save.
 */
const FAKE_BENCH =
  "const fs=require('fs'),p=require('path');" +
  "const dir=process.argv.find((a)=>a.startsWith('-cachedir=')).slice(10);" +
  "const lua=p.join(dir,'mods','OxiAgentBridge','42','media','lua','client');" +
  "const save=p.join(dir,'Saves'),storage=p.join(dir,'mod_storage','oxiagentbridge');" +
  "if(fs.existsSync(save)||!fs.existsSync(p.join(lua,'OxiAgentBridgeBench.lua')))process.exit(1);" +
  "const read=(...f)=>fs.readFileSync(p.join(dir,...f),'utf8');" +
  "const ms=(read('mods','default.txt').includes('TestPzB')?5:10)+(read('options.ini').includes('lightFPS=60')?1:0);" +
  "fs.mkdirSync(save);fs.mkdirSync(storage,{recursive:true});" +
  "fs.writeFileSync(p.join(dir,'console.txt'),'LOG  : Mod          f:0> loading TestPzA');" +
  "const note=(m,t)=>fs.writeFileSync(p.join(storage,'oxi_agent_bridge_new_'+m+'.txt'),t);" +
  "note('asked','x');setTimeout(()=>{note('entered','x');" +
  "setTimeout(()=>note('ready','idle 0 '+ms+':1000'),1100)},600)";

/** Puts Node in the game's place, running `script` with the arguments Oxisort adds. */
async function installFakeGame(app: App, script: string): Promise<void> {
  const gameDir = join(app.sandbox.root, "steam-library/steamapps/common/ProjectZomboid");
  await copyFile(process.execPath, join(gameDir, "ProjectZomboid64.exe"));
  const configDir = join(app.sandbox.configDir, "zomboid");
  await mkdir(configDir, { recursive: true });
  const settings = { launch_args: `-e "${script}" --` };
  await writeFile(join(configDir, "settings.json"), JSON.stringify(settings));
}

type Measure = { measure: string; median: number; change_percent?: number; clear?: boolean };
type Variant = {
  name: string;
  good_runs: number;
  measures: Measure[];
  runs: { outcome: string; not_loaded: string[]; log: string }[];
};

test("the CLI compares the list with two variants, each run in a new game", async ({ app }) => {
  await installFakeGame(app, FAKE_BENCH);
  const bench = (...args: string[]) =>
    promisify(execFile)(CLI_EXE, ["--game", "zomboid", "list", "bench", ...args], {
      env: {
        ...process.env,
        OXISORT_CONFIG_DIR: app.sandbox.configDir,
        OXISORT_HOME: app.sandbox.homeDir,
        OXISORT_STEAM_ROOT: join(app.sandbox.root, "steam-library"),
      },
    });
  await expect(bench("--variant", "typo:lightFSP=60")).rejects.toThrow(/lightFSP/);

  const { stdout } = await bench(
    "--runs",
    "2",
    "--variant",
    "with B:+TestPzB",
    "--variant",
    "light:lightFPS=60",
  );
  const { variants } = JSON.parse(stdout) as { variants: Variant[] };
  const fps = variants.map(({ name, good_runs, measures }) => ({
    name,
    good_runs,
    ...measures.find(({ measure }) => measure === "idle.average_fps"),
  }));
  expect(fps).toMatchObject([
    { name: "baseline", good_runs: 2, median: 100 },
    { name: "with B", good_runs: 2, median: 200, change_percent: 100, clear: true },
    { name: "light", good_runs: 2, median: 90.9, change_percent: -9.1, clear: true },
  ]);
  expect(variants[1]?.runs[0]?.not_loaded).toEqual(["TestPzB"]);
  const measured = variants[0]?.measures.map(({ measure }) => measure);
  expect(measured).toEqual(expect.arrayContaining(["load_seconds", "peak_memory_mb"]));
  const logs = variants.flatMap(({ runs }) => runs.map(({ log }) => log));
  expect(new Set(logs).size).toBe(6);
  expect(await readFile(logs[0] ?? "", "utf8")).toContain("loading TestPzA");

  for (const file of [USER_LIST, USER_OPTIONS] as const) {
    const text = await readFile(join(app.sandbox.root, file), "utf8");
    expect(text).toBe(ZOMBOID_FILES[file]);
  }
});
