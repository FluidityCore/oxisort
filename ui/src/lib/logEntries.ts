import { isKind, type LogFilter, type LogLine } from "./logLines";

export type LogOccurrence = { number: number; lines: LogLine[] };
export type LogEntry = LogLine & {
  id: number;
  occurrences: LogOccurrence[];
  modIds: string[];
  normalized: string;
  isNew: boolean;
};

// Generic .NET/Unity frames, method signatures and inner-exception separators.
const TRACE =
  /^(?:\s+at\s|\s*UnityEngine\.StackTraceUtility\b|\s*[\w.]+\.Log(?:\w*)?:|\s*[\w.+`<>]+[:.][\w`<>]+\s*\(|\s*(?:--->|--- End of))/i;

export function isTraceLine(text: string): boolean {
  return TRACE.test(text);
}

/** Build entries once per arriving batch; a trace belongs to its error header. */
export function collectEntries(lines: LogLine[], firstLine = 1): LogEntry[] {
  const entries: LogEntry[] = [];
  for (const [index, line] of lines.entries()) {
    const previous = entries.at(-1);
    if (previous?.level === "error" && isTraceLine(line.text)) {
      previous.occurrences[0]?.lines.push(line);
    } else {
      entries.push({
        ...line,
        id: index + firstLine,
        occurrences: [{ number: index + firstLine, lines: [line] }],
        modIds: [],
        normalized: "",
        isNew: false,
      });
    }
  }
  for (const entry of entries) {
    const members = entry.occurrences[0]?.lines ?? [];
    entry.lower = members.map((line) => line.lower).join("\n");
    entry.knownIssues = [...new Set(members.flatMap((line) => line.knownIssues))];
    entry.keyConflict = members.some((line) => line.keyConflict);
    entry.modProblem = members.some((line) => line.modProblem);
    entry.normalized = normalizeLogText(members.map((line) => line.text).join("\n"));
  }
  return entries;
}

/** Ignore volatile clocks, ticks and addresses without erasing meaningful numbers. */
export function normalizeLogText(text: string): string {
  return text
    .replace(/\[?\b\d{1,2}:\d{2}:\d{2}(?:[.,]\d+)?\]?/g, "<time>")
    .replace(/\b((?:game\s+)?ticks?\s*[:=#]?\s*)\d+\b/gi, "$1<tick>")
    .replace(/\b\d+\s*(ticks?)\b/gi, "<tick> $1")
    .replace(/\[0x[\da-f]+\]|\b0x[\da-f]+\b|<(?:0x)?[\da-f]{6,}>/gi, "<hash>")
    .trim();
}

/** Exact header text defines a repeated entry; retain every occurrence and trace. */
export function groupEntries(entries: LogEntry[]): LogEntry[] {
  const grouped = new Map<string, LogEntry>();
  for (const entry of entries) {
    const previous = grouped.get(entry.text);
    if (!previous) {
      grouped.set(entry.text, { ...entry, occurrences: [...entry.occurrences] });
      continue;
    }
    previous.occurrences.push(...entry.occurrences);
    previous.lower += `\n${entry.lower}`;
    previous.modIds = [...new Set([...previous.modIds, ...entry.modIds])];
    previous.knownIssues = [...new Set([...previous.knownIssues, ...entry.knownIssues])];
    previous.isNew ||= entry.isNew;
    previous.keyConflict ||= entry.keyConflict;
    previous.modProblem ||= entry.modProblem;
  }
  return [...grouped.values()];
}

export function filterEntries(
  entries: LogEntry[],
  filter: LogFilter,
  modId: string,
  onlyNew: boolean,
): LogEntry[] {
  const search = filter.search.trim().toLowerCase();
  const mods = filter.mod.map((text) => text.toLowerCase());
  return entries.filter(
    (entry) =>
      isKind(entry, filter.kind) &&
      (!search || entry.lower.includes(search)) &&
      (!modId || entry.modIds.includes(modId) || mods.some((mod) => entry.lower.includes(mod))) &&
      (!onlyNew || entry.isNew),
  );
}

export function markNewEntries(entries: LogEntry[], previous: Set<string> | null): LogEntry[] {
  return entries.map((entry) => ({
    ...entry,
    isNew: previous !== null && entry.level !== "info" && !previous.has(entry.normalized),
  }));
}
