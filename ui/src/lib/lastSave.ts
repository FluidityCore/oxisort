import type { ListName } from "@/state/modListReducer";

/** The mods of the latest saved game. */
export type SavedMods = {
  ids: ReadonlySet<string>;
  /** The mods it has with another version than the installed one. */
  changed: ReadonlySet<string>;
};

/** How a mod differs from the latest saved game. */
export type SaveMark = "new" | "changed" | "inSave";

/**
 * An active mod the save doesn't have is new, and one it has with another
 * version changed; an inactive mod the save has was in use when it was made.
 * Nothing is marked without a save to compare with.
 */
export function saveMark(
  list: ListName,
  id: string,
  save: SavedMods | undefined,
): SaveMark | undefined {
  if (!save) return undefined;
  if (list === "active") {
    if (!save.ids.has(id)) return "new";
    return save.changed.has(id) ? "changed" : undefined;
  }
  return save.ids.has(id) ? "inSave" : undefined;
}

/** The mods of either list that differ from the latest saved game. */
export function savedDifferences(
  active: string[],
  inactive: string[],
  save: SavedMods | undefined,
): Set<string> {
  if (!save) return new Set();
  return new Set([
    ...active.filter((id) => saveMark("active", id, save)),
    ...inactive.filter((id) => saveMark("inactive", id, save)),
  ]);
}
