import { readFile } from "node:fs/promises";
import { join } from "node:path";

import type { Sandbox } from "./sandbox";

/** The stand-in editor's file in the sandbox, for `seedFiles` and `dialogFile`. */
export const EDITOR_SCRIPT = "fake-editor.cmd";
const ARGS = "editor-args.txt";

/**
 * A stand-in text editor: it records each argument it was started with on its
 * own line, replacing what the last run recorded.
 */
export const FAKE_EDITOR = [
  "@echo off",
  `(for %%a in (%*) do echo %%~a)>"%~dp0${ARGS}"`,
  "exit /b 0",
  "",
].join("\r\n");

/** The arguments the app last started the stand-in editor with. */
export async function editorArgs(sandbox: Sandbox): Promise<string[]> {
  const text = await readFile(join(sandbox.root, ARGS), "utf8");
  return text.split(/\r?\n/).filter((line) => line !== "");
}
