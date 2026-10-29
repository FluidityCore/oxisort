import { useDeferredValue, useMemo, useRef, useState } from "react";
import type { VirtuosoHandle } from "react-virtuoso";

import { useLiveLog } from "@/hooks/useLiveLog";
import { useLogLines, useLogMatcher } from "@/hooks/useLogLines";
import { useLogs } from "@/hooks/useLogs";
import { filterLines, stepError, type LogKind, type LogLine } from "@/lib/logLines";
import type { ModsById } from "@/lib/types";

/**
 * Everything the log view shows and does: the file, its classified lines, the
 * filters, live following and error navigation. The text search is deferred, so
 * typing stays responsive while a big log is filtered.
 */
export function useLogView(gameId: string, mods: ModsById) {
  const { state, select, refresh } = useLogs(gameId);
  const content = state.status === "ready" ? state.content : null;
  const name = state.status === "ready" ? state.selected : null;
  const { lines, stats, append } = useLogLines(content?.text ?? null, useLogMatcher(gameId));
  const [kind, setKind] = useState<LogKind>("all");
  const [search, setSearch] = useState("");
  const [modId, setModId] = useState("");
  const [live, setLive] = useState(false);
  const [current, setCurrent] = useState<LogLine | null>(null);
  const list = useRef<VirtuosoHandle>(null);
  const deferredSearch = useDeferredValue(search);
  useLiveLog({ gameId, name, content, live, onAppend: append, onReset: refresh });

  const mod = mods[modId];
  const modTexts = useMemo(() => (mod ? [mod.name, mod.id.id] : []), [mod]);
  const shown = useMemo(
    () => filterLines(lines, { kind, search: deferredSearch, mod: modTexts }),
    [lines, kind, deferredSearch, modTexts],
  );

  const step = (direction: 1 | -1) => {
    const at = current ? shown.indexOf(current) : -1;
    const index = stepError(shown, at < 0 ? null : at, direction);
    if (index === null) return;
    setCurrent(shown[index] ?? null);
    list.current?.scrollToIndex({ index, align: "center" });
  };
  const toggleLive = () => {
    setLive(!live);
    if (!live) list.current?.scrollToIndex({ index: "LAST" });
  };

  return {
    state,
    name,
    content,
    stats,
    shown,
    total: lines.length,
    filter: { kind, setKind, search, setSearch, modId, setModId },
    live,
    toggleLive,
    current,
    step,
    list,
    select,
    refresh,
  };
}
