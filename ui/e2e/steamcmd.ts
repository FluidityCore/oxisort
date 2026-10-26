import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Sandbox } from "./sandbox";

/** What the stand-in SteamCMD does with one Workshop item. */
export type SteamCmdItem =
  /** Downloads a mod folder (with an About.xml) named by the item's id. */
  | { id: string; name: string; packageId: string }
  /** Reports that the download failed, with this reason. */
  | { id: string; fails: string };

const SCRIPT = "steamcmd.cmd";
const RECEIVED = "steamcmd-script.txt";
const STAGE = "steamcmd-stage";

function aboutXml(name: string, packageId: string): string {
  return `<?xml version="1.0" encoding="utf-8"?>
<ModMetaData>
  <name>${name}</name>
  <packageId>${packageId}</packageId>
  <supportedVersions><li>1.7</li></supportedVersions>
</ModMetaData>
`;
}

/** Batch code for one item: copy its staged folder in, or print its failure. */
function itemBlock(item: SteamCmdItem): string[] {
  const head = `if "%~2"=="${item.id}" (`;
  if ("fails" in item) {
    return [
      head,
      `  echo ERROR^^! Download item ${item.id} failed ^(${item.fails}^).`,
      "  exit /b 0",
      ")",
    ];
  }
  const target = `!DIR!\\steamapps\\workshop\\content\\%~1\\${item.id}`;
  return [
    head,
    "  echo Update state ^(0x61^) downloading, progress: 50.00",
    `  xcopy /E /I /Y /Q "%~dp0${STAGE}\\${item.id}" "${target}" >nul`,
    `  echo Success. Downloaded item ${item.id} to "${target}" ^(1024 bytes^)`,
    "  exit /b 0",
    ")",
  ];
}

/**
 * A stand-in for SteamCMD (`OXISORT_STEAMCMD`), given as `+runscript <file>`
 * like the real one. It keeps a copy of the script it received, and for each
 * `workshop_download_item` in it prints what `items` says: a Success line after
 * creating the item's folder under `force_install_dir`, or an ERROR line. Items
 * it knows nothing about get no output, as if SteamCMD had died on them.
 */
export async function writeSteamCmd(sandbox: Sandbox, items: SteamCmdItem[]): Promise<string> {
  for (const item of items) {
    if ("fails" in item) continue;
    const about = join(sandbox.root, STAGE, item.id, "About");
    await mkdir(about, { recursive: true });
    await writeFile(join(about, "About.xml"), aboutXml(item.name, item.packageId), "utf8");
  }
  const lines = [
    "@echo off",
    "setlocal enabledelayedexpansion",
    `copy /Y "%~2" "${join(sandbox.root, RECEIVED)}" >nul`,
    "echo Logging in user 'anonymous' to Steam Public...OK",
    'for /f "usebackq tokens=1*" %%a in ("%~2") do (',
    '  if "%%a"=="force_install_dir" set "DIR=%%~b"',
    '  if "%%a"=="workshop_download_item" for /f "tokens=1,2" %%x in ("%%b") do call :item %%x %%y',
    ")",
    "exit /b 0",
    ":item",
    ...items.flatMap(itemBlock),
    "exit /b 0",
  ];
  const script = join(sandbox.root, SCRIPT);
  await writeFile(script, `${lines.join("\r\n")}\r\n`, "utf8");
  return script;
}

/** The script the app last gave SteamCMD, one line per entry. */
export async function steamCmdScript(sandbox: Sandbox): Promise<string[]> {
  const text = await readFile(join(sandbox.root, RECEIVED), "utf8");
  return text.split(/\r?\n/).filter((line) => line !== "");
}
