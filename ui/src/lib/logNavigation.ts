import type { LogEntry } from "./logEntries";
import type { LogRow } from "./logRows";

export type LineTarget = { start: number; end: number; entry: LogEntry };
export type MinimapMark = {
  position: number;
  index: number;
  entryId: number;
  tone: "error" | "warning" | "accent";
};

/** Occurrences may be interleaved after grouping; binary lookup keeps jumps cheap. */
export function indexEntryLines(entries: LogEntry[]): LineTarget[] {
  return entries
    .flatMap((entry) =>
      entry.occurrences.map((occurrence) => ({
        start: occurrence.number,
        end: occurrence.number + occurrence.lines.length - 1,
        entry,
      })),
    )
    .sort((a, b) => a.start - b.start);
}

export function entryAtLine(index: LineTarget[], number: number): LineTarget | null {
  if (!Number.isSafeInteger(number) || number < 1) return null;
  let low = 0;
  let high = index.length - 1;
  while (low <= high) {
    const middle = Math.floor((low + high) / 2);
    const target = index[middle];
    if (!target) return null;
    if (number < target.start) high = middle - 1;
    else if (number > target.end) low = middle + 1;
    else return target;
  }
  return null;
}

/** Bound SVG size even when every one of 400k rows is an error or match. */
export function minimapMarks(
  rows: LogRow[],
  bookmarks: Set<number>,
  matches: Set<number>,
): MinimapMark[] {
  const marks = new Map<string, MinimapMark>();
  rows.forEach((row, index) => {
    const position = rows.length > 1 ? index / (rows.length - 1) : 0;
    const tones: MinimapMark["tone"][] = [];
    if (row.line.level === "error" || row.line.exception) tones.push("error");
    else if (row.line.level === "warning") tones.push("warning");
    if (bookmarks.has(row.entryId) || matches.has(row.entryId)) tones.push("accent");
    for (const tone of tones) {
      const key = `${tone}:${Math.floor(position * 511)}`;
      if (!marks.has(key)) marks.set(key, { position, index, entryId: row.entryId, tone });
    }
  });
  return [...marks.values()].sort((a, b) => a.position - b.position);
}

export function nearestMark(marks: MinimapMark[], position: number): MinimapMark | null {
  let closest: MinimapMark | null = null;
  for (const mark of marks)
    if (!closest || Math.abs(mark.position - position) < Math.abs(closest.position - position))
      closest = mark;
  return closest;
}

export function bookmarkedEntries(entries: LogEntry[], saved: Set<number>): Set<number> {
  return new Set(
    entries
      .filter((entry) => entry.occurrences.some(({ number }) => saved.has(number)))
      .map(({ id }) => id),
  );
}

/** Entries retain original first-line order, including after grouping and filtering. */
export function stepEntryId(
  ids: number[],
  current: number | null,
  direction: 1 | -1,
): number | null {
  if (!ids.length) return null;
  if (current === null) return (direction === 1 ? ids[0] : ids.at(-1)) ?? null;
  let low = 0;
  let high = ids.length;
  while (low < high) {
    const middle = Math.floor((low + high) / 2);
    const id = ids[middle] ?? -1;
    if (id < current || (direction === 1 && id === current)) low = middle + 1;
    else high = middle;
  }
  const index = direction === 1 ? low % ids.length : (low - 1 + ids.length) % ids.length;
  return ids[index] ?? null;
}
