import { MOD_COLORS } from "@/lib/modColors";
import type { FolderStats, ModsById, NotesById } from "@/lib/types";

/** What the inactive list is ordered by. */
export type SortField =
  | "name"
  | "author"
  | "size"
  | "modified"
  | "version"
  | "packageId"
  | "color"
  | "tags"
  | "remoteUpdated";

export type SortDirection = "asc" | "desc";

export type InactiveSort = { field: SortField; direction: SortDirection };

/** Folder size, newest file time and remote update time per mod id, once the backend has measured them. */
export type StatsById = Record<string, FolderStats>;

export const DEFAULT_SORT: InactiveSort = { field: "name", direction: "asc" };

export const SORT_FIELDS: { field: SortField }[] = [
  { field: "name" },
  { field: "author" },
  { field: "size" },
  { field: "modified" },
  { field: "version" },
  { field: "packageId" },
  { field: "color" },
  { field: "tags" },
  { field: "remoteUpdated" },
];

/** What a sort looks at besides the mod itself. */
export type SortSources = { stats: StatsById | null; notes: NotesById };

/** `ids` ordered by `sort`. Mods without a value for the field go last, either way. */
export function sortMods(
  ids: string[],
  mods: ModsById,
  sources: SortSources,
  sort: InactiveSort,
): string[] {
  const sign = sort.direction === "asc" ? 1 : -1;
  const value = (id: string) => sortValue(id, mods, sources, sort.field);
  const byName = (a: string, b: string) => mods[a].name.localeCompare(mods[b].name);
  return [...ids].sort((a, b) => {
    const left = value(a);
    const right = value(b);
    if (left === null || right === null) {
      return left === right ? byName(a, b) : left === null ? 1 : -1;
    }
    return sign * compareValues(left, right, sort.field) || byName(a, b);
  });
}

function sortValue(
  id: string,
  mods: ModsById,
  { stats, notes }: SortSources,
  field: SortField,
): string | number | null {
  switch (field) {
    case "name":
      return mods[id].name;
    case "author":
      return mods[id].authors.join(", ") || null;
    case "size":
      return stats?.[id]?.size ?? null;
    case "modified":
      return stats?.[id]?.modified ?? null;
    case "version":
      return mods[id].version || null;
    case "packageId":
      return mods[id].id.id;
    case "color":
      return colorRank(notes[id]?.color);
    case "tags":
      return tagsKey(notes[id]?.tags);
    case "remoteUpdated":
      return stats?.[id]?.remote_updated ?? null;
  }
}

/** Position of `color` in the palette, so colors group in the order the picker shows them. */
function colorRank(color: string | null | undefined): number | null {
  const rank = MOD_COLORS.findIndex((known) => known === color);
  return rank < 0 ? null : rank;
}

/** The mod's tags in alphabetical order, so mods with the same tags sit together. */
function tagsKey(tags: string[] | undefined): string | null {
  if (!tags?.length) return null;
  return [...tags].sort((a, b) => a.localeCompare(b)).join(", ");
}

/** Versions compare number by number, so 1.10 comes after 1.9. */
function compareValues(a: string | number, b: string | number, field: SortField): number {
  return typeof a === "string" && typeof b === "string"
    ? a.localeCompare(b, undefined, { numeric: field === "version" })
    : Number(a) - Number(b);
}
