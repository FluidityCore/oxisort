import type { LogFile } from "@/bindings";
import { isTraceLine } from "./logEntries";
import { logLevel, splitLog, type LogMatcher } from "./logLines";

/** Precise modification times also recognize a failure in the second of launch. */
export function updatedAfterLaunch(file: LogFile, launchedAt: number): boolean {
  return file.modified_ms > launchedAt;
}

/** Error lines of `text`, by the game's own level patterns when `matcher` has them. */
export function countLogErrors(text: string, matcher?: LogMatcher): number {
  return splitLog(text).filter((line) => !isTraceLine(line) && logLevel(line, matcher) === "error")
    .length;
}
