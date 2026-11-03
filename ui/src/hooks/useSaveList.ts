import { useCallback, useState, type Dispatch } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import { listToSave, type ModListAction, type ModListState } from "@/state/modListReducer";

/** A game file the list can't be saved into because it can't be read. */
export type DamagedFile = { path: string; message: string };

/**
 * Writes the active list to the game (mod ids only) and the dividers to Oxisort's
 * config. A damaged game file doesn't fail the save outright: it is kept in `damaged`
 * until the user asks to regenerate it or drops it.
 */
export function useSaveList(
  gameId: string,
  state: ModListState,
  dispatch: Dispatch<ModListAction>,
) {
  const [damaged, setDamaged] = useState<DamagedFile | null>(null);

  /** Resolves to whether it was saved. */
  const persist = useCallback(
    async (regenerate: boolean) => {
      if (state.status !== "ready") return false;
      const ids = listToSave(state);
      const result = regenerate
        ? await commands.regenerateActive(gameId, ids)
        : await commands.saveActive(gameId, ids);
      if (result.status === "error") {
        if (result.error.kind === "DamagedGameFile") setDamaged(result.error.detail);
        else toast.error(describeError(result.error));
        return false;
      }
      const kept = await commands.saveDividers(gameId, state.dividers);
      if (kept.status === "error") toast.error(describeError(kept.error));
      const dividers = kept.status === "ok" ? state.dividers : state.savedDividers;
      dispatch({ type: "saved", ids, dividers });
      toast.success(t("mods.toast.saved", { count: state.active.length }));
      return true;
    },
    [gameId, state, dispatch],
  );

  const save = useCallback(() => persist(false), [persist]);
  const regenerate = useCallback(() => {
    setDamaged(null);
    return persist(true);
  }, [persist]);

  return { save, damaged, regenerate, dismissDamaged: () => setDamaged(null) };
}
