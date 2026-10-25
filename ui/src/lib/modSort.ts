import type { FolderStats, ModsById } from "@/lib/types";

/** What the inactive list is ordered by. */
export type SortField = "name" | "author" | "size" | "modified";

export type SortDirection = "asc" | "desc";

export type InactiveSort = { field: SortField; direction: SortDirection };

/** Folder size and newest file time per mod id, once the backend has measured them. */
export type StatsById = Record<string, FolderStats>;

export const DEFAULT_SORT: InactiveSort = { field: "name", direction: "asc" };

export const SORT_FIELDS: { field: SortField; label: string }[] = [
  { field: "name", label: "Name" },
  { field: "author", label: "Author" },
  { field: "size", label: "Folder size" },
  { field: "modified", label: "Modified" },
];

/** `ids` ordered by `sort`. Mods without a value for the field go last, either way. */
export function sortMods(
  ids: string[],
  mods: ModsById,
  stats: StatsById | null,
  sort: InactiveSort,
): string[] {
  const sign = sort.direction === "asc" ? 1 : -1;
  const value = (id: string) => sortValue(id, mods, stats, sort.field);
  const byName = (a: string, b: string) => mods[a].name.localeCompare(mods[b].name);
  return [...ids].sort((a, b) => {
    const left = value(a);
    const right = value(b);
    if (left === null || right === null) {
      return left === right ? byName(a, b) : left === null ? 1 : -1;
    }
    return sign * compareValues(left, right) || byName(a, b);
  });
}

function sortValue(
  id: string,
  mods: ModsById,
  stats: StatsById | null,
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
  }
}

function compareValues(a: string | number, b: string | number): number {
  return typeof a === "string" && typeof b === "string"
    ? a.localeCompare(b)
    : Number(a) - Number(b);
}
