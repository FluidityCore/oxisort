import { useEffect, type Dispatch } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ScanResult } from "@/lib/types";
import type { ModListAction } from "@/state/modListReducer";

/**
 * Measures every mod's folder in the background after each scan and hands the
 * size and newest file time to the mod list, which sorts and filters with them.
 */
export function useFolderStats(
  gameId: string,
  scan: ScanResult | null,
  dispatch: Dispatch<ModListAction>,
): void {
  useEffect(() => {
    if (!scan) return;
    let current = true;
    void commands.modFolderStats(gameId).then((result) => {
      if (!current) return;
      if (result.status === "error") toast.error(describeError(result.error));
      else dispatch({ type: "stats", scan, stats: result.data });
    });
    return () => {
      current = false;
    };
  }, [gameId, scan, dispatch]);
}
