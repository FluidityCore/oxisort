import { useEffect, useMemo, useState } from "react";

import { commands, type LogFile } from "@/bindings";
import { comparisonBaseline, previousLog } from "@/lib/logComparison";
import type { LogMatcher } from "@/lib/logLines";
import { describeError } from "@/lib/messages";

type Baseline = { key: string; entries: Set<string> | null; error: string | null };

async function readBaseline(
  gameId: string,
  name: string,
  key: string,
  matcher: LogMatcher,
): Promise<Baseline> {
  const result = await commands.readLog(gameId, name);
  return result.status === "error"
    ? { key, entries: null, error: describeError(result.error) }
    : { key, entries: comparisonBaseline(result.data.text, matcher), error: null };
}

export function useLogComparison(
  gameId: string,
  files: LogFile[],
  selected: string | null,
  matcher: LogMatcher | null,
) {
  const name = previousLog(files, selected);
  const key = `${gameId}:${selected}:${name}`;
  const [enabled, setEnabled] = useState(false);
  const [onlyNew, setOnlyNew] = useState(false);
  const [baseline, setBaseline] = useState<Baseline | null>(null);
  useEffect(() => {
    if (!enabled || !name || !matcher) return;
    let current = true;
    void readBaseline(gameId, name, key, matcher).then((result) => {
      if (current) setBaseline(result);
    });
    return () => {
      current = false;
    };
  }, [enabled, gameId, name, key, matcher, files]);
  const previous = enabled && baseline?.key === key ? baseline.entries : null;
  const error = enabled && baseline?.key === key ? baseline.error : null;
  return useMemo(
    () => ({
      name,
      enabled,
      setEnabled,
      onlyNew,
      setOnlyNew,
      previous,
      error,
      loading: enabled && !!name && !previous && !error,
    }),
    [name, enabled, onlyNew, previous, error],
  );
}
