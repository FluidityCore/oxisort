import type { LogFile } from "@/bindings";

import { collectEntries } from "./logEntries";
import { classify, splitLog, type LogMatcher } from "./logLines";

/** list_logs returns newest first; compare against the next older file. */
export function previousLog(files: LogFile[], selected: string | null): string | null {
  const position = files.findIndex((file) => file.name === selected);
  return position < 0 ? null : (files[position + 1]?.name ?? null);
}

export function comparisonBaseline(text: string, matcher: LogMatcher): Set<string> {
  const lines = splitLog(text).map((text) => classify(text, matcher));
  return new Set(collectEntries(lines).map((entry) => entry.normalized));
}
