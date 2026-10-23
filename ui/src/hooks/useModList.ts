import { useCallback, useEffect, useReducer } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import { initialModListState, modListReducer } from "@/state/modListReducer";

/** Scans a game's mods and keeps the active/inactive lists. */
export function useModList(gameId: string) {
  const [state, dispatch] = useReducer(modListReducer, initialModListState);

  const scan = useCallback(async () => {
    dispatch({ type: "loading" });
    const result = await commands.scanMods(gameId);
    if (result.status === "ok") {
      dispatch({ type: "loaded", scan: result.data });
    } else {
      dispatch({ type: "failed", message: describeError(result.error) });
    }
  }, [gameId]);

  useEffect(() => {
    void scan();
  }, [scan]);

  const active = state.status === "ready" ? state.active : null;
  const sort = useCallback(async () => {
    if (!active) return;
    const result = await commands.sortMods(gameId, active);
    if (result.status === "ok") {
      dispatch({ type: "reorder", active: result.data });
      toast.success("Mods sorted");
    } else {
      toast.error(describeError(result.error));
    }
  }, [gameId, active]);

  return { state, dispatch, scan, sort };
}
