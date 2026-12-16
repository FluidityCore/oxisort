import { useDeferredValue, useMemo, useState } from "react";
import type { VirtuosoHandle } from "react-virtuoso";

import type { LogFile } from "@/bindings";
import { useLiveLog } from "@/hooks/useLiveLog";
import { useLogBookmarks } from "@/hooks/useLogBookmarks";
import { useLogComparison } from "@/hooks/useLogComparison";
import { useLogEntries, useLogExpansion } from "@/hooks/useLogEntries";
import { useLogLines, useLogMatcher } from "@/hooks/useLogLines";
import { useLogNavigation } from "@/hooks/useLogNavigation";
import { useLogPreferences } from "@/hooks/useLogPreferences";
import { useLogs } from "@/hooks/useLogs";
import { filterEntries, type LogEntry } from "@/lib/logEntries";
import type { LogKind } from "@/lib/logLines";
import { minimapMarks } from "@/lib/logNavigation";
import { searchEntries, stepMatch, type LogSearch } from "@/lib/logSearch";
import type { ModsById } from "@/lib/types";

const NO_FILES: LogFile[] = [];

export function useLogView(gameId: string, mods: ModsById, initialFile?: string) {
  const data = useLogData(gameId, mods, initialFile);
  const presentation = useLogPresentation(gameId, mods, data);
  const { shown, expansion, search, pinned } = presentation;
  const navigation = useLogNavigation({
    entries: shown,
    rows: expansion.rows,
    scope: `${gameId}:${data.name}`,
    reveal: expansion.revealLine,
  });
  const searchNavigation = useSearchNavigation(search, navigation.goToLine);
  const following = useLogFollowing(
    {
      gameId,
      name: data.name,
      content: data.content,
      onAppend: data.append,
      onReset: data.refresh,
    },
    navigation.list,
  );
  const preferences = useLogPreferences();
  return {
    ...data,
    ...presentation,
    ...following,
    ...navigation,
    ...expansion,
    searchNavigation,
    preferences,
    stepBookmark: (direction: 1 | -1) => navigation.stepIds(pinned, direction),
  };
}

function useLogData(gameId: string, mods: ModsById, initialFile?: string) {
  const logs = useLogs(gameId, initialFile);
  const { state } = logs;
  const content = state.status === "ready" ? state.content : null;
  const name = state.status === "ready" ? state.selected : null;
  const files = state.status === "ready" ? state.files : NO_FILES;
  const matcher = useLogMatcher(gameId);
  const { lines, stats, append, firstLine } = useLogLines(
    content?.text ?? null,
    matcher,
    content?.first_line ?? 1,
  );
  const comparison = useLogComparison(gameId, files, name, matcher);
  const entries = useLogEntries(lines, mods, comparison.previous, firstLine, matcher?.modFolders);
  return { ...logs, ...entries, content, name, stats, append, comparison, total: lines.length };
}

function useLogPresentation(gameId: string, mods: ModsById, data: ReturnType<typeof useLogData>) {
  const bookmarks = useLogBookmarks(gameId, data.name, data.entries);
  const filter = useLogFilter();
  const candidates = useShownEntries(
    data.entries,
    filter,
    mods,
    !!data.comparison.previous && data.comparison.onlyNew,
    bookmarks.ids,
  );
  const search = useMemo(
    () => searchEntries(candidates, filter.deferredSearch),
    [candidates, filter.deferredSearch],
  );
  const shown = search.entries;
  const expansion = useLogExpansion(shown, `${gameId}:${data.name}`);
  const marks = useMemo(
    () => minimapMarks(expansion.rows, bookmarks.ids, search.entryIds),
    [expansion.rows, bookmarks.ids, search.entryIds],
  );
  const pinned = useMemo(
    () => shown.filter(({ id }) => bookmarks.ids.has(id)).map(({ id }) => id),
    [shown, bookmarks.ids],
  );
  const byId = useMemo(() => new Map(shown.map((entry) => [entry.id, entry])), [shown]);
  return { bookmarks, filter, search, shown, expansion, marks, pinned, byId };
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
  const [caseSensitive, setCaseSensitive] = useState(false);
  const [regex, setRegex] = useState(false);
  const [modId, setModId] = useState("");
  const [onlyBookmarks, setOnlyBookmarks] = useState(false);
  const [similar, setSimilar] = useState<string | null>(null);
  const options = useMemo(
    () => ({ text: search, caseSensitive, regex }),
    [search, caseSensitive, regex],
  );
  const deferredSearch = useDeferredValue(options);
  return {
    kind,
    setKind,
    search,
    deferredSearch,
    setSearch,
    modId,
    setModId,
    caseSensitive,
    setCaseSensitive,
    regex,
    setRegex,
    onlyBookmarks,
    setOnlyBookmarks,
    similar,
    setSimilar,
  };
}

function useShownEntries(
  entries: LogEntry[],
  filter: ReturnType<typeof useLogFilter>,
  mods: ModsById,
  onlyNew: boolean,
  bookmarks: Set<number>,
) {
  const { kind, modId, onlyBookmarks, similar } = filter;
  const mod = mods[modId];
  return useMemo(
    () =>
      filterEntries(
        entries,
        { kind, search: "", mod: mod ? [mod.name, mod.id.id] : [] },
        modId,
        onlyNew,
      ).filter(
        (entry) =>
          (!onlyBookmarks || bookmarks.has(entry.id)) &&
          (similar === null || entry.normalized === similar),
      ),
    [entries, kind, modId, mod, onlyNew, bookmarks, onlyBookmarks, similar],
  );
}

function useSearchNavigation(search: LogSearch, goToLine: (line: number) => boolean) {
  const [visited, setVisited] = useState({ matches: search.matches, index: null as number | null });
  const current = visited.matches === search.matches ? visited.index : null;
  const step = (direction: 1 | -1) => {
    const index = stepMatch(search.matches.length, current, direction);
    const match = index === null ? undefined : search.matches[index];
    if (!match) return;
    goToLine(match.line);
    setVisited({ matches: search.matches, index });
  };
  return { current: current === null ? 0 : current + 1, total: search.matches.length, step };
}
