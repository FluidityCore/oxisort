import { useMemo, useState } from "react";

import { useOpenModUrl, useOpenWorkshopChangelog } from "@/hooks/useModPages";
import { prioritizeUpdatedErrors, type ModErrors } from "@/lib/logAttribution";
import type { StatsById } from "@/lib/modSort";
import { withWorkshopTimes } from "@/lib/recentUpdates";
import type { ModUpdate } from "@/lib/types";

export type LogUpdateSources = { stats: StatsById | null; days: number; updates: ModUpdate[] };

/** Uses the same update times and window as the mod lists, plus their existing Workshop actions. */
export function useLogModUpdates(gameId: string, errors: ModErrors[], sources: LogUpdateSources) {
  const { stats, days, updates } = sources;
  const [now] = useState(() => Date.now() / 1000);
  const ordered = useMemo(
    () => prioritizeUpdatedErrors(errors, withWorkshopTimes(stats, updates), days, null, now),
    [errors, stats, updates, days, now],
  );
  const onChangelog = useOpenWorkshopChangelog(gameId);
  const onWorkshop = useOpenModUrl(gameId);
  return { errors: ordered, onChangelog, onWorkshop };
}
