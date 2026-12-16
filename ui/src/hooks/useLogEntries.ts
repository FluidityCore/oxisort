import { useMemo, useState } from "react";

import { attributeEntries, indexLogMods } from "@/lib/logAttribution";
import { collectEntries, groupEntries, markNewEntries, type LogEntry } from "@/lib/logEntries";
import type { LogLine } from "@/lib/logLines";
import { entryRows, exportEntries, revealEntryLine, type LogExpansion } from "@/lib/logRows";
import type { ModsById } from "@/lib/types";

const GROUP_KEY = "oxisort.logGroupRepeated";
const NO_FOLDER_PATTERNS: RegExp[] = [];

function savedGrouping(): boolean {
  try {
    return localStorage.getItem(GROUP_KEY) === "true";
  } catch {
    return false;
  }
}

export function useLogEntries(
  lines: LogLine[],
  mods: ModsById,
  previous: Set<string> | null,
  firstLine = 1,
  modFolders = NO_FOLDER_PATTERNS,
) {
  const [grouped, setGrouped] = useState(savedGrouping);
  const index = useMemo(
    () =>
      indexLogMods(
        Object.values(mods).map((mod) => ({ id: mod.id.id, name: mod.name, path: mod.path })),
        modFolders,
      ),
    [mods, modFolders],
  );
  const attributed = useMemo(
    () => attributeEntries(collectEntries(lines, firstLine), index),
    [lines, index, firstLine],
  );
  const compared = useMemo(
    () => markNewEntries(attributed.entries, previous),
    [attributed.entries, previous],
  );
  const entries = useMemo(() => (grouped ? groupEntries(compared) : compared), [compared, grouped]);
  const toggleGrouped = () => {
    setGrouped(!grouped);
    try {
      localStorage.setItem(GROUP_KEY, String(!grouped));
    } catch {
      /* The view still works. */
    }
  };
  return { entries, errors: attributed.errors, grouped, toggleGrouped };
}

const EMPTY_EXPANSION: LogExpansion = { allTraces: false, traces: new Set(), groups: new Set() };

export function useLogExpansion(entries: LogEntry[], scope: unknown) {
  const [saved, setSaved] = useState({ scope, value: EMPTY_EXPANSION });
  const expansion = saved.scope === scope ? saved.value : EMPTY_EXPANSION;
  const update = (value: LogExpansion) => setSaved({ scope, value });
  const toggleTrace = (key: string) => {
    const traces = new Set(expansion.traces);
    if (traces.has(key)) traces.delete(key);
    else traces.add(key);
    update({ ...expansion, traces });
  };
  const toggleGroup = (id: number) => {
    const groups = new Set(expansion.groups);
    if (groups.has(id)) groups.delete(id);
    else groups.add(id);
    update({ ...expansion, groups });
  };
  const setAllTraces = (allTraces: boolean) =>
    update({ ...expansion, allTraces, traces: new Set() });
  const revealLine = (entry: LogEntry, number: number) => {
    update(revealEntryLine(expansion, entry, number));
  };
  const rows = useMemo(() => entryRows(entries, expansion), [entries, expansion]);
  const exported = useMemo(() => exportEntries(entries, expansion), [entries, expansion]);
  const hasTimes = useMemo(() => rows.some((row) => row.line.time), [rows]);
  return { rows, exported, hasTimes, toggleTrace, toggleGroup, setAllTraces, revealLine };
}
