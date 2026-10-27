import { useState, type Dispatch } from "react";

import { commands } from "@/bindings";
import { needsReview, reviewDependencies, type DependencyRow } from "@/lib/dependencyReview";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

export type SortReview = ReturnType<typeof useSortReview>;

/** Whether the game's settings say to sort without reviewing dependencies. */
async function reviewSkipped(gameId: string): Promise<boolean> {
  const result = await commands.getSettings(gameId);
  return result.status === "ok" && result.data.skip_dependency_review;
}

/** The dependencies of the active list; `null` if they couldn't be found out. */
async function findRows(gameId: string, ready: ReadyState): Promise<DependencyRow[] | null> {
  const [issues, inactive] = await Promise.all([
    commands.validateMods(gameId, ready.active),
    commands.inactiveDependencies(gameId, ready.active),
  ]);
  if (issues.status === "error" || inactive.status === "error") return null;
  return reviewDependencies(ready.active, inactive.data, issues.data, ready.mods);
}

/**
 * Sorting that first shows the dependencies the active list is missing (unless
 * the game's settings skip that), so the user can activate the inactive ones
 * first. `rows` is set while the review is open.
 */
export function useSortReview(
  gameId: string,
  ready: ReadyState | null,
  dispatch: Dispatch<ModListAction>,
  sort: (ids?: string[]) => Promise<void>,
) {
  const [rows, setRows] = useState<DependencyRow[] | null>(null);

  const request = async () => {
    if (!ready) return;
    const found = (await reviewSkipped(gameId)) ? null : await findRows(gameId, ready);
    if (found && needsReview(found)) setRows(found);
    else await sort();
  };

  const close = () => setRows(null);

  /** Sorts with `ids` (inactive mods) activated first; none sorts the list as it is. */
  const sortWith = async (ids: string[]) => {
    setRows(null);
    if (!ready || ids.length === 0) return sort();
    dispatch({ type: "activateMany", ids });
    const current = new Set(ready.active);
    await sort([...ready.active, ...ids.filter((id) => id in ready.mods && !current.has(id))]);
  };

  return { rows, request, close, sortWith };
}
