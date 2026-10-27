import {
  NO_FILTER,
  SEARCH_FIELDS,
  type IssueFilter,
  type ModFilter,
  type TagMode,
  type TypeFilter,
} from "@/lib/modFilter";
import type { ListName } from "@/state/modListReducer";

const ISSUES: IssueFilter[] = ["all", "errors", "warnings"];
const TYPES: TypeFilter[] = ["all", "code", "data"];
const TAG_MODES: TagMode[] = ["any", "all"];

/** One entry per game and list, so each list keeps its own filters. */
function storageKey(gameId: string, list: ListName): string {
  return `oxisort.filter.${gameId}.${list}`;
}

/** The filters this viewer left on last time, without the search text; none if unreadable. */
export function loadFilter(gameId: string, list: ListName): ModFilter {
  try {
    const text = localStorage.getItem(storageKey(gameId, list));
    return text ? parseFilter(JSON.parse(text)) : NO_FILTER;
  } catch {
    return NO_FILTER;
  }
}

export function saveFilter(gameId: string, list: ListName, filter: ModFilter): void {
  try {
    localStorage.setItem(storageKey(gameId, list), JSON.stringify({ ...filter, query: "" }));
  } catch {
    // Storage can be blocked; the filters then last until the app closes.
  }
}

/** Takes what is valid from stored JSON and falls back to the default for the rest. */
function parseFilter(value: unknown): ModFilter {
  if (value === null || typeof value !== "object") return NO_FILTER;
  const stored = value as Record<string, unknown>;
  return {
    query: "",
    field: oneOf(SEARCH_FIELDS, stored.field, NO_FILTER.field),
    sources: strings(stored.sources),
    issues: oneOf(ISSUES, stored.issues, NO_FILTER.issues),
    recent: stored.recent === true,
    type: oneOf(TYPES, stored.type, NO_FILTER.type),
    tags: strings(stored.tags),
    tagMode: oneOf(TAG_MODES, stored.tagMode, NO_FILTER.tagMode),
    untagged: stored.untagged === true,
    colors: strings(stored.colors),
    hide: stored.hide !== false,
  };
}

function oneOf<T extends string>(options: readonly T[], value: unknown, fallback: T): T {
  return options.find((option) => option === value) ?? fallback;
}

function strings(value: unknown): string[] {
  return Array.isArray(value) ? value.filter((item) => typeof item === "string") : [];
}
