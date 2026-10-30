import type { LogFile } from "@/bindings";
import { isTraceLine } from "./logEntries";
import { logLevel, splitLog } from "./logLines";

/** Precise modification times also recognize a failure in the second of launch. */
export function updatedAfterLaunch(file: LogFile, launchedAt: number): boolean {
  return file.modified_ms > launchedAt;
}

export function countLogErrors(text: string): number {
  return splitLog(text).filter((line) => !isTraceLine(line) && logLevel(line) === "error").length;
}
