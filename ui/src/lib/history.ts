import i18n from "i18next";

import type { ModsById, Snapshot } from "@/lib/types";

/** What restoring `snapshot` over `current` changes, ignoring order. */
export type ListDiff = { added: number; removed: number };

export function diffLists(snapshot: string[], current: string[]): ListDiff {
  const before = new Set(current);
  const after = new Set(snapshot);
  return {
    added: [...after].filter((id) => !before.has(id)).length,
    removed: [...before].filter((id) => !after.has(id)).length,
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
