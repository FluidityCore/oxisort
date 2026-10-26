import { useCallback, type Dispatch } from "react";
import { t } from "i18next";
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
    if (ids.length === 0) {
      toast(t("mods.toast.noDependencies"));
      return;
    }
    dispatch({ type: "activateMany", ids });
    toast.success(t("mods.toast.activatedDependencies", { count: ids.length }), {
      action: { label: t("mods.toast.sortAction"), onClick: onSort },
    });
  }, [gameId, active, dispatch, onSort]);
}
