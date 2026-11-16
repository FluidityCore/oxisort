import type { LogFile } from "@/bindings";
import { isTraceLine } from "./logEntries";
import { logLevel, splitLog, type LogMatcher } from "./logLines";

/** Precise modification times also recognize a failure in the second of launch. */
export function updatedAfterLaunch(file: LogFile, launchedAt: number): boolean {
  return file.modified_ms > launchedAt;
}

/**
 * What to look at once the game has exited: a crash report written since the
 * launch, or else the newest log if it was written since then. `files` comes
 * newest first, as the backend lists them.
 */
export function exitLog(
  files: LogFile[],
  launchedAt: number,
): { name: string; crashed: boolean } | null {
  const crash = files.find((file) => file.crash && updatedAfterLaunch(file, launchedAt));
  if (crash) return { name: crash.name, crashed: true };
  const latest = files.find((file) => !file.crash);
  return latest && updatedAfterLaunch(latest, launchedAt)
    ? { name: latest.name, crashed: false }
    : null;
}

/** Error lines of `text`, by the game's own level patterns when `matcher` has them. */
export function countLogErrors(text: string, matcher?: LogMatcher): number {
  return splitLog(text).filter((line) => !isTraceLine(line) && logLevel(line, matcher) === "error")
    .length;
}
