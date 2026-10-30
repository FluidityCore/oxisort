import { useMemo, useState } from "react";

import type { LogEntry } from "@/lib/logEntries";
import { bookmarkedEntries } from "@/lib/logNavigation";

// A session outlives the viewer mounting/unmounting; nothing is written to disk.
const SESSION_BOOKMARKS = new Map<string, Set<number>>();
const EMPTY = new Set<number>();

export function useLogBookmarks(gameId: string, name: string | null, entries: LogEntry[]) {
  const scope = `${gameId}:${name ?? ""}`;
  const [state, setState] = useState({ scope, value: SESSION_BOOKMARKS.get(scope) ?? EMPTY });
  const saved = state.scope === scope ? state.value : (SESSION_BOOKMARKS.get(scope) ?? EMPTY);
  const ids = useMemo(() => bookmarkedEntries(entries, saved), [entries, saved]);
  const byId = useMemo(() => new Map(entries.map((entry) => [entry.id, entry])), [entries]);
  const toggle = (id: number) => {
    const entry = byId.get(id);
    if (!entry) return;
    const next = new Set(saved);
    if (ids.has(id)) for (const occurrence of entry.occurrences) next.delete(occurrence.number);
    else next.add(id);
    SESSION_BOOKMARKS.set(scope, next);
    setState({ scope, value: next });
  };
  return { ids, toggle };
}
