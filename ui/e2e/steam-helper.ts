import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Sandbox } from "./sandbox";

/** What the stand-in helper prints when a test sets no report: Steam is never used. */
export const NO_STEAM_REPORT = { status: "failed", message: "the e2e tests never use Steam" };

const SCRIPT = "steam-helper.cmd";
const REPORT = "steam-helper.json";
const ARGS = "steam-helper-args.txt";

/**
 * A stand-in for the app's Steamworks helper (`OXISORT_STEAM_HELPER`): it
 * records its arguments and prints `report`, so no test talks to the real Steam.
 */
export async function writeSteamHelper(sandbox: Sandbox, report: unknown): Promise<string> {
  const reportPath = join(sandbox.root, REPORT);
  await writeFile(reportPath, JSON.stringify(report), "utf8");
  const script = join(sandbox.root, SCRIPT);
  const lines = ["@echo off", `echo %*> "${join(sandbox.root, ARGS)}"`, `type "${reportPath}"`];
  await writeFile(script, `${lines.join("\r\n")}\r\n`, "utf8");
  return script;
}

/** The arguments the app last started the helper with. */
export async function steamHelperArgs(sandbox: Sandbox): Promise<string[]> {
  const text = await readFile(join(sandbox.root, ARGS), "utf8");
  return text.trim().split(/\s+/);
}
