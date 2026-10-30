import type { LogEntry } from "./logEntries";

export type SearchOptions = { text: string; caseSensitive: boolean; regex: boolean };
export type MatchRange = { start: number; end: number };
export type LogMatch = MatchRange & { entryId: number; line: number };
export type LogSearch = ReturnType<typeof searchEntries>;

export function compileSearch(options: SearchOptions): {
  pattern: RegExp | null;
  invalid: boolean;
} {
  if (!options.text) return { pattern: null, invalid: false };
  const source = options.regex ? options.text : options.text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  try {
    return { pattern: new RegExp(source, options.caseSensitive ? "g" : "gi"), invalid: false };
  } catch {
    return { pattern: null, invalid: true };
  }
}

/** Search each original line once, retaining offsets for rendering and navigation. */
export function searchEntries(entries: LogEntry[], options: SearchOptions) {
  const { pattern, invalid } = compileSearch(options);
  const matches: LogMatch[] = [];
  const ranges = new Map<number, MatchRange[]>();
  const entryIds = new Set<number>();
  if (!pattern) return { entries, matches, ranges, entryIds, invalid };
  for (const entry of entries) {
    for (const occurrence of entry.occurrences) {
      for (const [offset, line] of occurrence.lines.entries()) {
        const number = occurrence.number + offset;
        const found = [...line.text.matchAll(pattern)].map((match) => ({
          start: match.index,
          end: match.index + match[0].length,
        }));
        if (!found.length) continue;
        ranges.set(number, found);
        entryIds.add(entry.id);
        for (const range of found) matches.push({ ...range, entryId: entry.id, line: number });
      }
    }
  }
  return {
    entries: entries.filter((entry) => entryIds.has(entry.id)),
    matches,
    ranges,
    entryIds,
    invalid,
  };
}

export function stepMatch(size: number, current: number | null, direction: 1 | -1): number | null {
  if (!size) return null;
  return ((current ?? (direction === 1 ? -1 : size)) + direction + size) % size;
}
