import type { ListName } from "@/state/modListReducer";

/** How a mod differs from the latest saved game. */
export type SaveMark = "new" | "inSave";

/**
 * An active mod the save doesn't have is new; an inactive mod the save has was
 * in use when it was made. Nothing is marked without a save to compare with.
 */
export function saveMark(
  list: ListName,
  id: string,
  save: ReadonlySet<string> | undefined,
): SaveMark | undefined {
  if (!save) return undefined;
  if (list === "active") return save.has(id) ? undefined : "new";
  return save.has(id) ? "inSave" : undefined;
}

/** The mods of either list that differ from the latest saved game. */
export function savedDifferences(
  active: string[],
  inactive: string[],
  save: ReadonlySet<string> | undefined,
): Set<string> {
  if (!save) return new Set();
  return new Set([
    ...active.filter((id) => saveMark("active", id, save)),
    ...inactive.filter((id) => saveMark("inactive", id, save)),
  ]);
}
