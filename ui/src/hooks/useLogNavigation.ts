import { useEffect, useMemo, useRef, useState } from "react";
import type { VirtuosoHandle } from "react-virtuoso";

import type { LogEntry } from "@/lib/logEntries";
import { entryAtLine, indexEntryLines, stepEntryId } from "@/lib/logNavigation";
import type { LogRow } from "@/lib/logRows";

type Visit = { scope: string; id: number | null; line: number | null; scroll: boolean };

type NavigationOptions = {
  entries: LogEntry[];
  rows: LogRow[];
  scope: string;
  reveal: (entry: LogEntry, line: number) => void;
};

export function useLogNavigation({ entries, rows, scope, reveal }: NavigationOptions) {
  const selection = useLogSelection(scope);
  const list = useRowJump(rows, selection.visited, scope);
  const index = useMemo(() => indexEntryLines(entries), [entries]);
  const errors = useMemo(
    () => entries.filter((entry) => entry.level === "error").map(({ id }) => id),
    [entries],
  );
  const goToLine = (line: number): boolean => {
    const target = entryAtLine(index, line);
    if (!target) return false;
    reveal(target.entry, line);
    selection.jump(target.entry.id, line);
    return true;
  };
  return {
    ...selection,
    list,
    goToLine,
    step: (direction: 1 | -1) => selection.stepIds(errors, direction),
  };
}

function useLogSelection(scope: string) {
  const [visited, setVisited] = useState<Visit>({ scope, id: null, line: null, scroll: false });
  const currentEntryId = visited.scope === scope ? visited.id : null;
  const jump = (id: number, line: number | null = null) =>
    setVisited({ scope, id, line, scroll: true });
  const selectEntry = (id: number) => setVisited({ scope, id, line: null, scroll: false });
  const stepIds = (ids: number[], direction: 1 | -1) => {
    const id = stepEntryId(ids, currentEntryId, direction);
    if (id !== null) jump(id);
  };
  return {
    visited,
    currentEntryId,
    currentLine: visited.scope === scope ? visited.line : null,
    jump,
    selectEntry,
    stepIds,
  };
}

function useRowJump(rows: LogRow[], visited: Visit, scope: string) {
  const list = useRef<VirtuosoHandle>(null);
  const positions = useMemo(() => rowPositions(rows), [rows]);
  useEffect(() => {
    if (visited.scope !== scope || visited.id === null || !visited.scroll) return;
    const position =
      (visited.line === null ? undefined : positions.lines.get(visited.line)) ??
      positions.entries.get(visited.id);
    if (position !== undefined) list.current?.scrollToIndex({ index: position, align: "center" });
  }, [visited, positions, scope]);
  return list;
}

function rowPositions(rows: LogRow[]) {
  const entries = new Map<number, number>();
  const lines = new Map<number, number>();
  rows.forEach((row, position) => {
    if (!entries.has(row.entryId)) entries.set(row.entryId, position);
    if (!lines.has(row.number)) lines.set(row.number, position);
  });
  return { entries, lines };
}
