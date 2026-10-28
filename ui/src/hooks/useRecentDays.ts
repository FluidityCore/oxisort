import { useEffect, useState } from "react";

import { commands } from "@/bindings";
import { RECENT_DAYS } from "@/lib/recentUpdates";

export type RecentDays = {
  /** How many days back a mod counts as recently updated. */
  days: number;
  /** Takes a value that was just saved in the settings. */
  setDays: (days: number) => void;
};

/** The game's saved "recently updated" window, or the default until it is known. */
export function useRecentDays(gameId: string): RecentDays {
  const [days, setDays] = useState(RECENT_DAYS);

  useEffect(() => {
    let current = true;
    void commands.getSettings(gameId).then((result) => {
      if (current)
        setDays(
          result.status === "ok" ? (result.data.recent_update_days ?? RECENT_DAYS) : RECENT_DAYS,
        );
    });
    return () => {
      current = false;
    };
  }, [gameId]);

  return { days, setDays };
}
