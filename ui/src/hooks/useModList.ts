import { useCallback, useEffect, useReducer, useRef } from "react";
import { t } from "i18next";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { useSaveList } from "@/hooks/useSaveList";
import { describeError, noActiveList } from "@/lib/messages";
import { loadSort } from "@/lib/sortPreference";
import type { Mod, ScanResult } from "@/lib/types";
import { initialModListState, missingActive, modListReducer } from "@/state/modListReducer";

/**
 * Scans a game's mods and keeps the active/inactive lists. With `fixedOrder`
 * the game decides the load order, so the active list follows it.
 */
export function useModList(gameId: string, onShowMissing: () => void, fixedOrder = false) {
  const [state, dispatch] = useReducer(modListReducer, initialModListState);

  const scan = useCallback(async () => {
    dispatch({ type: "loading" });
    const [result, notes] = await Promise.all([
      commands.scanMods(gameId),
      commands.getListNotes(gameId),
    ]);
    if (result.status === "ok") {
      // Read now rather than kept in state: a rescan keeps whatever order was chosen last.
      const kept = notes.status === "ok" ? notes.data : { dividers: [], mods: {} };
      dispatch({ type: "loaded", scan: result.data, sort: loadSort(), notes: kept });
      notifyLoaded(result.data, onShowMissing);
      void notifyIndependentList(gameId);
    } else {
      dispatch({ type: "failed", message: describeError(result.error) });
    }
  }, [gameId, onShowMissing]);

  useEffect(() => {
    void scan();
  }, [scan]);

  useInstancePathChanges(gameId, scan);
  useExternalNotes(gameId, state, dispatch);
  useCopyChanges(gameId, dispatch);

  const active = state.status === "ready" ? state.active : null;
  // A toast's "Sort" action outlives the render that created it.
  const latestActive = useRef(active);
  useEffect(() => {
    latestActive.current = active;
  }, [active]);
  /** Sorts the active list, or `ids` when given (a list that was just changed). */
  const sort = useCallback(
    async (ids?: string[]) => {
      const list = ids ?? latestActive.current;
      if (!list) return;
      const result = await commands.sortMods(gameId, list);
      if (result.status === "ok") {
        dispatch({ type: "reorder", active: result.data });
        toast.success(t("mods.toast.sorted"));
      } else {
        toast.error(describeError(result.error));
      }
    },
    [gameId],
  );

  useGameOrder(gameId, fixedOrder, active, dispatch);
  const saving = useSaveList(gameId, state, dispatch);

  return { state, dispatch, scan, sort, ...saving };
}

/** Puts the active list back in the game's order whenever mods are enabled or disabled. */
function useGameOrder(
  gameId: string,
  fixedOrder: boolean,
  active: string[] | null,
  dispatch: React.Dispatch<Parameters<typeof modListReducer>[1]>,
) {
  const latest = useRef(active);
  useEffect(() => {
    latest.current = active;
  }, [active]);
  // The set of active mods, not their order: reordering alone doesn't sort again.
  const members = active ? [...active].sort().join("\n") : null;
  useEffect(() => {
    const list = latest.current;
    if (!fixedOrder || members === null || !list) return;
    let stale = false;
    void commands.sortMods(gameId, list).then((result) => {
      if (stale || result.status !== "ok") return;
      if (result.data.join("\n") !== list.join("\n")) {
        dispatch({ type: "reorder", active: result.data });
      }
    });
    return () => {
      stale = true;
    };
  }, [gameId, fixedOrder, members, dispatch]);
}

async function notifyIndependentList(gameId: string): Promise<void> {
  const result = await commands.takeActiveListNotice(gameId);
  if (result.status === "ok" && result.data) {
    toast.info(t("instances.independentList"), { duration: 10000 });
  }
}

function useCopyChanges(
  gameId: string,
  dispatch: React.Dispatch<Parameters<typeof modListReducer>[1]>,
) {
  useEffect(() => {
    const subscription = listen<[string, Mod[]]>(
      "mod-copies-changed",
      ({ payload: [key, mods] }) => {
        if (key === gameId) dispatch({ type: "copies", mods });
      },
    );
    return () => {
      void subscription.then((stop) => stop());
    };
  }, [gameId, dispatch]);
}

function notifyLoaded(scan: ScanResult, onShowMissing: () => void) {
  if (!scan.active) {
    toast.info(noActiveList());
    return;
  }
  const missing = missingActive(scan);
  if (missing.length > 0) {
    toast.warning(
      t("mods.toast.missingActive", { count: missing.length, ids: missing.join(", ") }),
      { action: { label: t("mods.toast.view"), onClick: onShowMissing } },
    );
  }
}

function useInstancePathChanges(gameId: string, scan: () => Promise<void>) {
  useEffect(() => {
    const subscription = listen<string>("instance-paths-changed", (event) => {
      if (event.payload === gameId) void scan();
    });
    return () => {
      void subscription.then((stop) => stop());
    };
  }, [gameId, scan]);
}

/** Reloads persisted notes on focus without touching unsaved list changes. */
function useExternalNotes(
  gameId: string,
  state: ReturnType<typeof modListReducer>,
  dispatch: React.Dispatch<Parameters<typeof modListReducer>[1]>,
) {
  const latest = useRef(state);
  useEffect(() => {
    latest.current = state;
  }, [state]);
  useEffect(() => {
    let disposed = false;
    const refresh = async () => {
      const before = latest.current;
      if (before.status !== "ready") return;
      const result = await commands.getListNotes(gameId);
      const current = latest.current;
      if (disposed || result.status !== "ok" || current.status !== "ready") return;
      if (current.notes !== before.notes) return;
      const ids = new Set([...Object.keys(before.notes), ...Object.keys(result.data.mods)]);
      for (const id of ids) {
        const note = result.data.mods[id] ?? { color: null, tags: [], comment: "" };
        dispatch({ type: "setNote", id, note });
      }
    };
    const onFocus = () => void refresh();
    window.addEventListener("focus", onFocus);
    return () => {
      disposed = true;
      window.removeEventListener("focus", onFocus);
    };
  }, [gameId, dispatch]);
}
