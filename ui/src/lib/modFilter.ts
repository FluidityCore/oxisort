import type { IssuesById, ModsById } from "@/lib/types";

/** Which issues a list shows: all mods, or only those with errors or warnings. */
export type IssueFilter = "all" | "errors" | "warnings";

export type ModFilter = {
  query: string;
  /** Mod sources to show (e.g. "workshop"); empty shows every source. */
  sources: string[];
  issues: IssueFilter;
};

export const NO_FILTER: ModFilter = { query: "", sources: [], issues: "all" };

export function isFiltering(filter: ModFilter): boolean {
  return filter.query.trim() !== "" || filter.sources.length > 0 || filter.issues !== "all";
}

/** The ids matching `filter`, in their original order. */
export function filterMods(
  ids: string[],
  mods: ModsById,
  issues: IssuesById,
  filter: ModFilter,
): string[] {
  const needle = filter.query.trim().toLowerCase();
  return ids.filter(
    (id) =>
      (!needle || mods[id].name.toLowerCase().includes(needle) || id.includes(needle)) &&
      (filter.sources.length === 0 || filter.sources.includes(mods[id].source)) &&
      hasIssues(issues[id], filter.issues),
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
