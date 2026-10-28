import i18n from "i18next";

import type { ModsById, Snapshot } from "@/lib/types";

/** What restoring `snapshot` over `current` changes, ignoring order. */
export type ListDiff = { added: number; removed: number };

/** The ids of `ids` that `other` doesn't have, in order. */
function idsMissingFrom(ids: string[], other: string[]): string[] {
  const known = new Set(other);
  return ids.filter((id) => !known.has(id));
}

export function diffLists(snapshot: string[], current: string[]): ListDiff {
  return {
    added: idsMissingFrom(snapshot, current).length,
    removed: idsMissingFrom(current, snapshot).length,
  };
}

/** How the list `to` differs from the list `from`, with ids in the order they appear. */
export type SnapshotDiff = {
  /** In `to` but not in `from`. */
  added: string[];
  /** In `from` but not in `to`. */
  removed: string[];
  /** In both, but moved relative to the other mods they share. */
  reordered: string[];
  /** Added or removed mods that are installed now. */
  installed: string[];
  /** Added or removed mods that are not installed now. */
  uninstalled: string[];
};

/** Indices into `values` of one longest strictly increasing run. */
function longestIncreasingRun(values: number[]): Set<number> {
  const tails: number[] = [];
  const previous: number[] = [];
  values.forEach((value, index) => {
    let low = 0;
    let high = tails.length;
    while (low < high) {
      const middle = (low + high) >> 1;
      if (values[tails[middle]] < value) low = middle + 1;
      else high = middle;
    }
    previous[index] = low > 0 ? tails[low - 1] : -1;
    tails[low] = index;
  });
  const run = new Set<number>();
  for (let at = tails.length > 0 ? tails[tails.length - 1] : -1; at >= 0; at = previous[at]) {
    run.add(at);
  }
  return run;
}

/**
 * The mods both lists share that changed place: the shared mods are kept in
 * the longest order `from` and `to` agree on, and the rest are the moved ones.
 */
function reorderedIds(from: string[], to: string[]): string[] {
  const position = new Map(to.map((id, index) => [id, index]));
  const shared = from.flatMap((id) => {
    const at = position.get(id);
    return at === undefined ? [] : [{ id, at }];
  });
  const stays = longestIncreasingRun(shared.map(({ at }) => at));
  return shared.filter((_, index) => !stays.has(index)).map(({ id }) => id);
}

/** Compares two saved lists; `mods` is the current scan, to tell what is installed. */
export function compareSnapshots(from: string[], to: string[], mods: ModsById): SnapshotDiff {
  const added = idsMissingFrom(to, from);
  const removed = idsMissingFrom(from, to);
  const changed = [...added, ...removed];
  return {
    added,
    removed,
    reordered: reorderedIds(from, to),
    installed: changed.filter((id) => id in mods),
    uninstalled: changed.filter((id) => !(id in mods)),
  };
}

/** A snapshot's installed mods, in order, and the ids that aren't installed. */
export function splitSnapshot(
  snapshot: Snapshot,
  mods: ModsById,
): { active: string[]; missing: string[] } {
  const active = snapshot.active.filter((id) => id in mods);
  const missing = snapshot.active.filter((id) => !(id in mods));
  return { active, missing };
}

export function formatSavedAt(snapshot: Snapshot): string {
  return new Date(snapshot.saved_at * 1000).toLocaleString(i18n.language);
}
