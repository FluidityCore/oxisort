import { useCallback, type Dispatch } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ModListAction } from "@/state/modListReducer";

/** Activates every installed mod the active list requires, then offers to sort. */
export function useActivateDependencies(
  gameId: string,
  active: string[],
  dispatch: Dispatch<ModListAction>,
  onSort: () => void,
) {
  return useCallback(async () => {
    const result = await commands.inactiveDependencies(gameId, active);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    const ids = result.data;
    if (ids.length === 0) return;
    dispatch({ type: "activateMany", ids });
    toast.success(`Activated ${ids.length} ${ids.length === 1 ? "dependency" : "dependencies"}`, {
      action: { label: "Sort", onClick: onSort },
    });
  }, [gameId, active, dispatch, onSort]);
}
