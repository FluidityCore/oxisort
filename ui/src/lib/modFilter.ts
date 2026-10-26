import type { StatsById } from "@/lib/modSort";
import type { IssuesById, ModsById, NotesById } from "@/lib/types";

/** How far back "recently updated" reaches. */
export const RECENT_DAYS = 7;

const SECONDS_PER_DAY = 24 * 60 * 60;

/** Which issues a list shows: all mods, or only those with errors or warnings. */
export type IssueFilter = "all" | "errors" | "warnings";

export type ModFilter = {
  query: string;
  /** Mod sources to show (e.g. "workshop"); empty shows every source. */
  sources: string[];
  issues: IssueFilter;
  /** Only mods whose folder changed in the last `RECENT_DAYS` days. */
  recent: boolean;
};

export const NO_FILTER: ModFilter = { query: "", sources: [], issues: "all", recent: false };

export function isFiltering(filter: ModFilter): boolean {
  return (
    filter.query.trim() !== "" ||
    filter.sources.length > 0 ||
    filter.issues !== "all" ||
    filter.recent
  );
}

/**
 * The ids matching `filter`, in their original order. The search also matches the
 * mods' tags. `now` is in seconds; mods whose folder time isn't known (yet) never
 * count as recently updated.
 */
export function filterMods(
  ids: string[],
  mods: ModsById,
  issues: IssuesById,
  stats: StatsById | null,
  filter: ModFilter,
  notes: NotesById = {},
  now = Date.now() / 1000,
): string[] {
  const needle = filter.query.trim().toLowerCase();
  const since = now - RECENT_DAYS * SECONDS_PER_DAY;
  return ids.filter(
    (id) =>
      (!needle || matchesQuery(id, mods, notes, needle)) &&
      (filter.sources.length === 0 || filter.sources.includes(mods[id].source)) &&
      hasIssues(issues[id], filter.issues) &&
      (!filter.recent || (stats?.[id]?.modified ?? 0) >= since),
  );
}

function matchesQuery(id: string, mods: ModsById, notes: NotesById, needle: string): boolean {
  return (
    mods[id].name.toLowerCase().includes(needle) ||
    id.includes(needle) ||
    (notes[id]?.tags ?? []).some((tag) => tag.toLowerCase().includes(needle))
  );
}

function hasIssues(modIssues: IssuesById[string] | undefined, wanted: IssueFilter): boolean {
  if (wanted === "all") return true;
  const severity = wanted === "errors" ? "Error" : "Warning";
  return (modIssues ?? []).some((issue) => issue.severity === severity);
}

/** Every source among the scanned mods, sorted, for the filter buttons. */
export function sourcesOf(mods: ModsById): string[] {
  return [...new Set(Object.values(mods).map((mod) => mod.source))].sort();
}
