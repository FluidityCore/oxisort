import { useCallback, type Dispatch } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ModNote } from "@/lib/types";
import type { ModListAction } from "@/state/modListReducer";

/** Saves a mod's color, tags and comment in Oxisort's config, then shows them. */
export function useModNotes(gameId: string, dispatch: Dispatch<ModListAction>) {
  return useCallback(
    async (id: string, note: ModNote) => {
      const result = await commands.saveModNote(gameId, id, note);
      if (result.status === "error") toast.error(describeError(result.error));
      else dispatch({ type: "setNote", id, note: result.data });
    },
    [gameId, dispatch],
  );
}
