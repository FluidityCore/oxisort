import { copyFile, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { modsConfigXml, INITIAL_ACTIVE, addMod } from "./sandbox";
import { button, chooseMenuItem, listIds } from "./ui";

/**
 * Node standing in for RimWorld: it reads the list from its `-savedatafolder`, and when Agent
 * Bridge loads last it writes Agent Bridge's startup line to the game's Player.log (`log`), then
 * waits until Oxisort closes it.
 */
const fakeRimWorld = (log: string) =>
  "const fs=require('fs'),p=require('path'),n=String.fromCharCode(10);" +
  "const dir=process.argv.find((a)=>a.startsWith('-savedatafolder=')).slice(16);" +
  "const list=fs.readFileSync(p.join(dir,'Config','ModsConfig.xml'),'utf8');" +
  "const last=list.split('</activeMods>')[0].split('<li>').pop();" +
  `const line=(text)=>fs.appendFileSync(${JSON.stringify(log)},'2026-11-23 12:30:00.000  '+text+n);` +
  `fs.writeFileSync(${JSON.stringify(log)},'=== Waylith log ==='+n);` +
  "line('ERROR [Verse] Exception in TestMod.Startup: a test error');" +
  "if(last.startsWith('akseleron.agentbridge'))line('INFO [Verse] [AgentBridge] 1.1.7: 110 commands (0 from other mods), Harmony on, listening on 127.0.0.1:8765');" +
  "for(const signal of ['SIGHUP','SIGINT','SIGTERM','SIGBREAK'])process.on(signal,()=>process.exit(0));" +
  "setInterval(()=>{},1000);setTimeout(()=>process.exit(1),120000);";

/** Makes RimWorld's executable a Node running the fake game. */
async function withFakeRimWorld(app: App): Promise<void> {
  await copyFile(process.execPath, join(app.sandbox.gameDir, "RimWorld.exe"));
  const settingsFile = join(app.sandbox.configDir, "rimworld", "settings.json");
  const saved = JSON.parse(await readFile(settingsFile, "utf8")) as object;
  const log = join(app.sandbox.logDir, "Player.log");
  const launchArgs = `-e "${fakeRimWorld(log)}" --`;
  await writeFile(settingsFile, JSON.stringify({ ...saved, launch_args: launchArgs }));
}

test("testing the list loads Agent Bridge last in a folder of its own and reads Player.log", async ({
  app,
}) => {
  test.setTimeout(120_000);
  await addMod(app.sandbox, "agent-bridge", {
    name: "Agent Bridge",
    packageId: "akseleron.agentbridge",
  });
  await button(app.page, "Rescan").click();
  await expect.poll(() => listIds(app.page, "inactive")).toContain("akseleron.agentbridge");
  await withFakeRimWorld(app);

  await chooseMenuItem(app.page, "Mods", "Test the list…");
  const report = app.page.getByTestId("list-test");
  await expect(report).toHaveAttribute("data-outcome", "loaded", { timeout: 60_000 });
  await expect(report).toContainText("a test error");
  await expect(report.getByTestId("list-test-missing")).toHaveCount(0);

  const list = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(list).toBe(modsConfigXml(INITIAL_ACTIVE));
});

test("without Agent Bridge, testing the list says so and doesn't start the game", async ({
  app,
}) => {
  await withFakeRimWorld(app);

  await chooseMenuItem(app.page, "Mods", "Test the list…");
  await expect(app.page.getByRole("dialog")).toContainText("akseleron.agentbridge");
});
