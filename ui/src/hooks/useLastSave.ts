import { useEffect, useState } from "react";

import { commands } from "@/bindings";
import type { ScanResult } from "@/lib/types";

export type LastSave = {
  /** Ids of the mods the latest save was made with; `null` while off or if the game has no save. */
  ids: ReadonlySet<string> | null;
  /** Turns the comparison on or off after the setting was saved. */
  setEnabled: (enabled: boolean) => void;
};

/**
 * The mods of the game's latest save while the comparison setting is on. It
 * looks again after each scan, so a save made since is taken into account.
 */
export function useLastSave(gameId: string, scan: ScanResult | null): LastSave {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [ids, setIds] = useState<ReadonlySet<string> | null>(null);

  useEffect(() => {
    let current = true;
    void commands.getSettings(gameId).then((result) => {
      if (current) setEnabled(result.status === "ok" && result.data.compare_last_save);
    });
    return () => {
      current = false;
    };
  }, [gameId]);

  useEffect(() => {
    if (!enabled || !scan) return;
    let current = true;
    void commands.latestSaveMods(gameId).then((result) => {
      if (!current) return;
      setIds(result.status === "ok" && result.data ? new Set(result.data) : null);
    });
    return () => {
      current = false;
    };
  }, [gameId, enabled, scan]);

  return { ids: enabled && scan ? ids : null, setEnabled };
}
