import type { LogEntry, LogOccurrence } from "./logEntries";
import type { LogLine } from "./logLines";

export type LogExpansion = { allTraces: boolean; traces: Set<string>; groups: Set<number> };
export type LogRow = {
  key: string;
  entryId: number;
  line: LogLine;
  number: number;
  repeat: number;
  traceSize: number;
  traceKey: string;
  traceOpen: boolean;
  groupOpen: boolean;
  depth: number;
  isNew: boolean;
};

export function traceIsOpen(key: string, expansion: LogExpansion): boolean {
  return expansion.allTraces !== expansion.traces.has(key);
}

export function revealEntryLine(
  expansion: LogExpansion,
  entry: LogEntry,
  number: number,
): LogExpansion {
  const occurrence = entry.occurrences.find(
    (item) => number >= item.number && number < item.number + item.lines.length,
  );
  if (!occurrence) return expansion;
  const groups = new Set(expansion.groups);
  const traces = new Set(expansion.traces);
  if (occurrence !== entry.occurrences[0]) groups.add(entry.id);
  const key = `${entry.id}:${occurrence.number}`;
  if (number > occurrence.number) {
    if (expansion.allTraces) traces.delete(key);
    else traces.add(key);
  }
  return { ...expansion, groups, traces };
}

function occurrenceRows(
  entry: LogEntry,
  occurrence: LogOccurrence,
  expansion: LogExpansion,
  depth: number,
): LogRow[] {
  const key = `${entry.id}:${occurrence.number}`;
  const traceOpen = traceIsOpen(key, expansion);
  const header = occurrence.lines[0];
  if (!header) return [];
  const row: LogRow = {
    key,
    entryId: entry.id,
    line: header,
    number: occurrence.number,
    repeat: 1,
    traceSize: occurrence.lines.length - 1,
    traceKey: key,
    traceOpen,
    groupOpen: false,
    depth,
    isNew: entry.isNew,
  };
  const rows = [row];
  if (traceOpen)
    for (const [index, line] of occurrence.lines.entries()) {
      if (index > 0)
        rows.push({
          ...row,
          key: `${key}:${index}`,
          line,
          number: occurrence.number + index,
          traceSize: 0,
          depth: depth + 1,
          isNew: false,
        });
    }
  return rows;
}

/** Expanded occurrences and trace frames remain virtualized individual rows. */
export function entryRows(entries: LogEntry[], expansion: LogExpansion): LogRow[] {
  return entries.flatMap((entry) => {
    const first = entry.occurrences[0];
    if (!first) return [];
    const rows = occurrenceRows(entry, first, expansion, 0);
    const row = rows[0];
    if (!row) return [];
    row.key = `entry:${entry.id}`;
    row.line = entry;
    row.repeat = entry.occurrences.length;
    row.groupOpen = expansion.groups.has(entry.id);
    if (row.repeat > 1 && row.groupOpen) {
      rows.splice(1);
      row.traceSize = 0;
      for (const occurrence of entry.occurrences) {
        for (const child of occurrenceRows(entry, occurrence, expansion, 1)) rows.push(child);
      }
    }
    return rows;
  });
}

/** Grouped exports contain each matching header once, even with occurrences expanded. */
export function exportEntries(entries: LogEntry[], expansion: LogExpansion): LogLine[] {
  return entries.flatMap((entry) => {
    const first = entry.occurrences[0];
    if (!first) return [];
    const repeat = entry.occurrences.length;
    const header = { ...entry, text: repeat > 1 ? `${entry.text} ×${repeat}` : entry.text };
    const frames = traceIsOpen(`${entry.id}:${first.number}`, expansion)
      ? first.lines.slice(1)
      : [];
    return [header, ...frames];
  });
}
