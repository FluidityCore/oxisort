import { DEFAULT_SORT, SORT_FIELDS, type InactiveSort, type SortDirection } from "@/lib/modSort";

const STORAGE_KEY = "oxisort.inactiveSort";

const DIRECTIONS: SortDirection[] = ["asc", "desc"];

/** The sort this viewer chose last time, or the default if none was saved or readable. */
export function loadSort(): InactiveSort {
  try {
    return parseSort(localStorage.getItem(STORAGE_KEY));
  } catch {
    return DEFAULT_SORT;
  }
}

export function saveSort(sort: InactiveSort): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(sort));
  } catch {
    // Storage can be blocked; the choice then lasts until the app closes.
  }
}

function parseSort(text: string | null): InactiveSort {
  if (!text) return DEFAULT_SORT;
  const value: Partial<InactiveSort> | null = JSON.parse(text);
  const field = SORT_FIELDS.find((option) => option.field === value?.field)?.field;
  const direction = DIRECTIONS.find((option) => option === value?.direction);
  return field && direction ? { field, direction } : DEFAULT_SORT;
}
