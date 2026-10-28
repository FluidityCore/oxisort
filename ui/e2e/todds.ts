import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Sandbox } from "./sandbox";

const SCRIPT = "todds.cmd";
const ARGS = "todds-args.txt";
const PATHS = "todds-paths.txt";
const FAIL = "todds-fail.txt";

/**
 * A stand-in for todds (`OXISORT_TODDS`). It records the arguments it was run
 * with and the list of folders it was given (its last argument), prints a few
 * lines like the real one and exits successfully, unless `failToddsNext` was called.
 */
export async function writeTodds(sandbox: Sandbox): Promise<string> {
  const lines = [
    "@echo off",
    `echo %* >"${join(sandbox.root, ARGS)}"`,
    'for %%a in (%*) do set "LIST=%%~a"',
    `copy /Y "%LIST%" "${join(sandbox.root, PATHS)}" >nul`,
    `if exist "%~dp0${FAIL}" (echo todds could not run & exit /b 1)`,
    "echo Retrieving files to be processed.",
    "echo Progress: 1/2",
    "echo Progress: 2/2",
    "echo Total time: 0.1 seconds",
    "exit /b 0",
  ];
  const script = join(sandbox.root, SCRIPT);
  await writeFile(script, `${lines.join("\r\n")}\r\n`, "utf8");
  return script;
}

/** Makes the stand-in todds fail from now on. */
export async function failToddsNext(sandbox: Sandbox): Promise<void> {
  await writeFile(join(sandbox.root, FAIL), "", "utf8");
}

/** The arguments the app last ran todds with, space separated. */
export async function toddsArgs(sandbox: Sandbox): Promise<string> {
  return (await readFile(join(sandbox.root, ARGS), "utf8")).trim();
}

/** The folders the app last gave todds to process, one per entry. */
export async function toddsFolders(sandbox: Sandbox): Promise<string[]> {
  const text = await readFile(join(sandbox.root, PATHS), "utf8");
  return text.split(/\r?\n/).filter((line) => line !== "");
}
