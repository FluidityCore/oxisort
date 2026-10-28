import { t } from "i18next";
import { useState, type Dispatch } from "react";
import { toast } from "sonner";

import { formatSavedAt, splitSnapshot } from "@/lib/history";
import type { Snapshot } from "@/lib/types";
import { listToSave, type ModListAction, type ModListState } from "@/state/modListReducer";

/**
 * Opens the history and restores a snapshot on screen, like an import: nothing
 * is written to the game until the user saves.
 */
export function useHistoryDialog(
  state: ModListState,
  dispatch: Dispatch<ModListAction>,
  guard: (action: () => void) => void,
) {
  const [open, setOpen] = useState(false);
  const ready = state.status === "ready" ? state : null;

  const restore = (snapshot: Snapshot) => {
    if (!ready) return;
    setOpen(false);
    guard(() => {
      const { active, missing } = splitSnapshot(snapshot, ready.mods);
      dispatch({ type: "import", active, missing });
      toast.success(t("history.restored", { date: formatSavedAt(snapshot) }));
    });
  };

  return {
    open,
    setOpen,
    current: ready ? listToSave(ready) : [],
    mods: ready?.mods ?? {},
    restore,
  };
}
