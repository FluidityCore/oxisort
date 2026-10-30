import { useDeferredValue, useMemo, useRef, useState } from "react";
import type { VirtuosoHandle } from "react-virtuoso";

import type { LogFile } from "@/bindings";
import { useLiveLog } from "@/hooks/useLiveLog";
import { useLogComparison } from "@/hooks/useLogComparison";
import { useLogEntries, useLogExpansion } from "@/hooks/useLogEntries";
import { useLogLines, useLogMatcher } from "@/hooks/useLogLines";
import { useLogs } from "@/hooks/useLogs";
import { filterEntries, type LogEntry } from "@/lib/logEntries";
import { stepError, type LogKind } from "@/lib/logLines";
import type { LogRow } from "@/lib/logRows";
import type { ModsById } from "@/lib/types";

const NO_FILES: LogFile[] = [];

export function useLogView(gameId: string, mods: ModsById) {
  const { state, select, refresh } = useLogs(gameId);
  const content = state.status === "ready" ? state.content : null;
  const name = state.status === "ready" ? state.selected : null;
  const files = state.status === "ready" ? state.files : NO_FILES;
  const matcher = useLogMatcher(gameId);
  const { lines, stats, append } = useLogLines(content?.text ?? null, matcher);
  const comparison = useLogComparison(gameId, files, name, matcher);
  const entries = useLogEntries(lines, mods, comparison.previous);
  const filter = useLogFilter();
  const shown = useShownEntries(
    entries.entries,
    filter,
    mods,
    !!comparison.previous && comparison.onlyNew,
  );
  const expansion = useLogExpansion(shown, content);
  const navigation = useErrorNavigation(shown, expansion.rows, content);
  const following = useLogFollowing(
    { gameId, name, content, onAppend: append, onReset: refresh },
    navigation.list,
  );
  return {
    state,
    name,
    content,
    stats,
    shown,
    total: lines.length,
    filter,
    ...following,
    ...navigation,
    ...expansion,
    ...entries,
    comparison,
    select,
    refresh,
  };
}

function useLogFollowing(
  options: Omit<Parameters<typeof useLiveLog>[0], "live">,
  list: React.RefObject<VirtuosoHandle | null>,
) {
  const [live, setLive] = useState(false);
  useLiveLog({ ...options, live });
  const toggleLive = () => {
    setLive(!live);
    if (!live) list.current?.scrollToIndex({ index: "LAST" });
  };
  return { live, toggleLive };
}

function useLogFilter() {
  const [kind, setKind] = useState<LogKind>("all");
  const [search, setSearch] = useState("");
  const [modId, setModId] = useState("");
  const deferredSearch = useDeferredValue(search);
  return { kind, setKind, search, deferredSearch, setSearch, modId, setModId };
}

function useShownEntries(
  entries: LogEntry[],
  filter: ReturnType<typeof useLogFilter>,
  mods: ModsById,
  onlyNew: boolean,
) {
  const { kind, deferredSearch: search, modId } = filter;
  const mod = mods[modId];
  return useMemo(
    () =>
      filterEntries(
        entries,
        { kind, search, mod: mod ? [mod.name, mod.id.id] : [] },
        modId,
        onlyNew,
      ),
    [entries, kind, search, modId, mod, onlyNew],
  );
}

function useErrorNavigation(entries: LogEntry[], rows: LogRow[], scope: unknown) {
  const [visited, setVisited] = useState<{ scope: unknown; id: number | null }>({
    scope,
    id: null,
  });
  const current = visited.scope === scope ? visited.id : null;
  const list = useRef<VirtuosoHandle>(null);
  const positions = useMemo(() => {
    const found = new Map<number, number>();
    rows.forEach((row, index) => {
      if (!found.has(row.entryId)) found.set(row.entryId, index);
    });
    return found;
  }, [rows]);
  const entryPositions = useMemo(
    () => new Map(entries.map((entry, index) => [entry.id, index])),
    [entries],
  );
  const step = (direction: 1 | -1) => {
    const index = stepError(
      entries,
      current === null ? null : (entryPositions.get(current) ?? null),
      direction,
    );
    const entry = index === null ? null : entries[index];
    if (!entry) return;
    setVisited({ scope, id: entry.id });
    list.current?.scrollToIndex({ index: positions.get(entry.id) ?? 0, align: "center" });
  };
  return { currentEntryId: current, step, list };
}
