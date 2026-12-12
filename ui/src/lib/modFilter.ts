import type { StatsById } from "@/lib/modSort";
import { RECENT_DAYS, isRecentlyUpdated } from "@/lib/recentUpdates";
import type { IssuesById, Mod, ModNote, ModsById, NotesById } from "@/lib/types";

/** Which issues a list shows: all mods, or only those with errors or warnings. */
export type IssueFilter = "all" | "errors" | "warnings" | "versions";

/** What the search box looks at: every field, or just one. */
export const SEARCH_FIELDS = [
  "all",
  "name",
  "author",
  "packageId",
  "workshopId",
  "version",
  "notes",
  "tags",
] as const;

export type SearchField = (typeof SEARCH_FIELDS)[number];

/** Mods with code (e.g. C#), mods that are only data (e.g. XML), or both. */
export type TypeFilter = "all" | "code" | "data";

/** `any`: a mod needs one of the chosen tags; `all`: it needs every one of them. */
export type TagMode = "any" | "all";

/** Stands for "no color" among the chosen colors. */
export const NO_COLOR = "none";

export type ModFilter = {
  query: string;
  field: SearchField;
  /** Mod sources to show (e.g. "workshop"); empty shows every source. */
  sources: string[];
  issues: IssueFilter;
  /** Only mods updated in the last few days (see `isRecentlyUpdated`). */
  recent: boolean;
  type: TypeFilter;
  /** Tags to show, combined by `tagMode`; empty puts no condition on tags. */
  tags: string[];
  tagMode: TagMode;
  /** Also show the mods that have no tags. */
  untagged: boolean;
  /** Colors to show, `NO_COLOR` for mods without one; empty shows every color. */
  colors: string[];
  /** Hide the mods that don't match, or only dim them. */
  hide: boolean;
};

export const NO_FILTER: ModFilter = {
  query: "",
  field: "all",
  sources: [],
  issues: "all",
  recent: false,
  type: "all",
  tags: [],
  tagMode: "any",
  untagged: false,
  colors: [],
  hide: true,
};

/** How many of the filters in the panel (type, tags, color) are on. */
export function panelFilterCount(filter: ModFilter): number {
  const tags = filter.tags.length > 0 || filter.untagged;
  return [filter.type !== "all", tags, filter.colors.length > 0].filter(Boolean).length;
}

export function isFiltering(filter: ModFilter): boolean {
  return (
    filter.query.trim() !== "" ||
    filter.sources.length > 0 ||
    filter.issues !== "all" ||
    filter.recent ||
    panelFilterCount(filter) > 0
  );
}

/**
 * The ids matching `filter`, in their original order. `now` is in seconds and
 * `recentDays` how far back "recently updated" reaches; mods whose update time
 * isn't known (yet) never count as recently updated.
 */
export function filterMods(
  ids: string[],
  mods: ModsById,
  issues: IssuesById,
  stats: StatsById | null,
  filter: ModFilter,
  notes: NotesById = {},
  now = Date.now() / 1000,
  recentDays = RECENT_DAYS,
): string[] {
  const needle = filter.query.trim().toLowerCase();
  return ids.filter(
    (id) =>
      (!needle || matchesQuery(id, mods[id], notes[id], needle, filter.field)) &&
      (filter.sources.length === 0 || filter.sources.includes(mods[id].source)) &&
      hasIssues(issues[id], filter.issues) &&
      (!filter.recent || isRecentlyUpdated(stats?.[id], recentDays, now)) &&
      matchesType(mods[id], filter.type) &&
      matchesTags(notes[id]?.tags ?? [], filter) &&
      (filter.colors.length === 0 || filter.colors.includes(notes[id]?.color ?? NO_COLOR)),
  );
}

/** The texts of `mod` that the search looks at for `field`. */
function searchTexts(id: string, mod: Mod, note: ModNote | undefined, field: SearchField) {
  const texts: Record<Exclude<SearchField, "all">, string[]> = {
    name: [mod.name],
    author: mod.authors,
    packageId: [id],
    workshopId: [extraText(mod, "workshop_id")],
    version: [mod.version ?? "", ...mod.supported_versions],
    notes: [note?.comment ?? ""],
    tags: note?.tags ?? [],
  };
  return field === "all" ? Object.values(texts).flat() : texts[field];
}

function matchesQuery(
  id: string,
  mod: Mod,
  note: ModNote | undefined,
  needle: string,
  field: SearchField,
): boolean {
  return searchTexts(id, mod, note, field).some((text) => text.toLowerCase().includes(needle));
}

/** A string the game adapter put in `mod.extra`, or "" if it didn't. */
function extraText(mod: Mod, key: string): string {
  const extra: unknown = mod.extra;
  if (extra === null || typeof extra !== "object") return "";
  const value = (extra as Record<string, unknown>)[key];
  return typeof value === "string" ? value : "";
}

/**
 * Whether the game adapter says the mod ships code; `undefined` when it doesn't
 * say, so such a mod is neither a code mod nor a data one.
 */
export function hasCode(mod: Mod): boolean | undefined {
  const extra: unknown = mod.extra;
  if (extra === null || typeof extra !== "object") return undefined;
  const value = (extra as Record<string, unknown>).has_code;
  return typeof value === "boolean" ? value : undefined;
}

/** Whether the game's adapter says which mods have code; games where it doesn't have no type filter. */
export function knowsTypes(mods: ModsById): boolean {
  return Object.values(mods).some((mod) => hasCode(mod) !== undefined);
}

function matchesType(mod: Mod, type: TypeFilter): boolean {
  if (type === "all") return true;
  const code = hasCode(mod);
  return code !== undefined && code === (type === "code");
}

function matchesTags(modTags: string[], filter: ModFilter): boolean {
  if (filter.tags.length === 0 && !filter.untagged) return true;
  if (filter.untagged && modTags.length === 0) return true;
  if (filter.tags.length === 0) return false;
  const has = (tag: string) => modTags.includes(tag);
  return filter.tagMode === "all" ? filter.tags.every(has) : filter.tags.some(has);
}

function hasIssues(modIssues: IssuesById[string] | undefined, wanted: IssueFilter): boolean {
  if (wanted === "all") return true;
  if (wanted === "versions")
    return (modIssues ?? []).some((issue) => issue.kind === "UnsupportedVersion");
  const severity = wanted === "errors" ? "Error" : "Warning";
  return (modIssues ?? []).some((issue) => issue.severity === severity);
}

/** Every source among the scanned mods, sorted, for the filter buttons. */
export function sourcesOf(mods: ModsById): string[] {
  return [...new Set(Object.values(mods).map((mod) => mod.source))].sort();
}

/** Every tag the user gave to any mod, sorted, for the tag filter. */
export function tagsOf(notes: NotesById): string[] {
  return [...new Set(Object.values(notes).flatMap((note) => note.tags))].sort();
}
