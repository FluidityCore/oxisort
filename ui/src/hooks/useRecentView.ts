import { useMemo, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import { recentIds, withWorkshopTimes } from "@/lib/recentUpdates";
import type { ModUpdate } from "@/lib/types";
import type { ReadyState } from "@/state/modListReducer";

/**
 * The mods updated in the last `days` days, a counter that narrows the lists to
 * them, the stats with the Workshop times a mod update check found, and how to
 * open a mod's changelog.
 */
export function useRecentView(
  gameId: string,
  state: ReadyState,
  days: number,
  updates: ModUpdate[],
) {
  const [only, setOnly] = useState(false);
  const { active, inactive, mods } = state;
  const stats = useMemo(() => withWorkshopTimes(state.stats, updates), [state.stats, updates]);
  const recent = useMemo(
    () => recentIds([...active.filter((id) => id in mods), ...inactive], stats, days),
    [active, inactive, mods, stats, days],
  );
  const filtering = only && recent.size > 0;
  const openChangelog = async (id: string) => {
    const result = await commands.openWorkshopChangelog(gameId, id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  return {
    stats,
    onlyIds: filtering ? recent : undefined,
    counter:
      recent.size > 0
        ? { count: recent.size, on: filtering, onToggle: () => setOnly(!only) }
        : undefined,
    openChangelog: (id: string) => void openChangelog(id),
  };
}
