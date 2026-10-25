import type { Mod, ModsById, ScanResult } from "@/lib/types";

export type ReadyState = {
  status: "ready";
  scan: ScanResult;
  /** One mod per id: the first copy found, the same one the backend uses. */
  mods: ModsById;
  /** Every installed copy, only for ids installed more than once. */
  copies: Record<string, Mod[]>;
  active: string[];
  inactive: string[];
  /** Ids in the active list that aren't installed. Kept, and saved, until removed. */
  missing: string[];
  /** What the game's file holds, as last read or saved; `null` if it can't be saved. */
  saved: string[] | null;
  selected: string | null;
};

export type ModListState =
  { status: "loading" } | { status: "error"; message: string } | ReadyState;

export type ModListAction =
  | { type: "loading" }
  | { type: "loaded"; scan: ScanResult }
  | { type: "failed"; message: string }
  | { type: "activate"; id: string }
  | { type: "deactivate"; id: string }
  /** Appends installed mods to the end of the active list, keeping inactive sorted. */
  | { type: "activateMany"; ids: string[] }
  /** Drag and drop: into the active list at `index` (end if omitted), or out of it. */
  | { type: "move"; id: string; to: ListName; index?: number }
  | { type: "reorder"; active: string[] }
  | { type: "removeMissing"; id: string }
  /** A mod list read from a file: its installed mods become the active list. */
  | { type: "import"; active: string[]; missing: string[] }
  /** A mod list read from a file: its new installed mods go to the end of the active list. */
  | { type: "append"; active: string[]; missing: string[] }
  | { type: "saved"; ids: string[] }
  | { type: "select"; id: string };

export type ListName = "active" | "inactive";

export const initialModListState: ModListState = { status: "loading" };

/** Moves `id` to `to`, keeping the inactive list sorted by name. */
function move(state: ReadyState, id: string, to: ListName, index?: number): ReadyState {
  const active = state.active.filter((other) => other !== id);
  const inactive = state.inactive.filter((other) => other !== id);
  if (to === "inactive") {
    return { ...state, active, inactive: [...inactive, id].sort(byName(state.mods)) };
  }
  const at = Math.min(Math.max(index ?? active.length, 0), active.length);
  return { ...state, active: [...active.slice(0, at), id, ...active.slice(at)], inactive };
}

function activateMany(state: ReadyState, ids: string[]): ReadyState {
  const current = new Set(state.active);
  const added = unique(ids).filter((id) => id in state.mods && !current.has(id));
  const addedSet = new Set(added);
  return {
    ...state,
    active: [...state.active, ...added],
    inactive: state.inactive.filter((id) => !addedSet.has(id)),
  };
}

/** Installed mods in `ids` that aren't active yet, once each, in file order. */
export function appendable(state: ReadyState, ids: string[]): string[] {
  const current = new Set(state.active);
  return unique(ids).filter((id) => id in state.mods && !current.has(id));
}

/** Adds the file's new installed mods to the end, and its missing ids to `missing`. */
function appendActive(state: ReadyState, ids: string[], missing: string[]): ReadyState {
  const added = appendable(state, ids);
  const next = activateMany(state, added);
  const known = new Set([...state.active, ...state.missing]);
  const newMissing = unique(missing).filter((id) => !known.has(id) && !(id in state.mods));
  return { ...next, missing: [...state.missing, ...newMissing] };
}

function byName(mods: ModsById) {
  return (a: string, b: string) => mods[a].name.localeCompare(mods[b].name);
}

function indexMods(scanned: Mod[]): { mods: ModsById; copies: Record<string, Mod[]> } {
  const all: Record<string, Mod[]> = {};
  for (const mod of scanned) (all[mod.id.id] ??= []).push(mod);
  const mods = Object.fromEntries(Object.entries(all).map(([id, list]) => [id, list[0]]));
  const copies = Object.fromEntries(Object.entries(all).filter(([, list]) => list.length > 1));
  return { mods, copies };
}

/** `active` in its order; every other installed mod goes inactive. */
function replaceActive(state: ReadyState, ids: string[], missing: string[]): ReadyState {
  const active = ids.filter((id) => id in state.mods);
  return { ...state, active, inactive: inactiveFor(state.mods, active), missing: unique(missing) };
}

function unique(ids: string[]): string[] {
  return [...new Set(ids)];
}

/** Installed mods not in `active`, sorted by name. */
function inactiveFor(mods: ModsById, active: string[]): string[] {
  const activeSet = new Set(active);
  return Object.keys(mods)
    .filter((id) => !activeSet.has(id))
    .sort(byName(mods));
}

function loaded(scan: ScanResult): ReadyState {
  const { mods, copies } = indexMods(scan.report.mods);
  // Without the game's own list, every scanned mod starts active.
  const active = scan.active ? scan.active.filter((id) => id in mods) : Object.keys(mods);
  const inactive = inactiveFor(mods, active);
  const missing = missingActive(scan);
  return {
    status: "ready",
    scan,
    mods,
    copies,
    active,
    inactive,
    missing,
    saved: scan.active ? [...active, ...missing] : null,
    selected: active[0] ?? null,
  };
}

/** Ids in the game's active list that aren't installed, once each, in order. */
export function missingActive(scan: ScanResult): string[] {
  const installed = new Set(scan.report.mods.map((m) => m.id.id));
  return unique((scan.active ?? []).filter((id) => !installed.has(id)));
}

/** What saving writes: the active mods, then the missing ones (the game ignores those). */
export function listToSave(state: ReadyState): string[] {
  return [...state.active, ...state.missing];
}

/** Whether the list to save differs from what the game has saved. */
export function hasUnsavedChanges(state: ModListState): boolean {
  if (state.status !== "ready" || !state.saved) return false;
  const { saved } = state;
  const current = listToSave(state);
  return saved.length !== current.length || saved.some((id, i) => id !== current[i]);
}

export function modListReducer(state: ModListState, action: ModListAction): ModListState {
  if (action.type === "loading") return { status: "loading" };
  if (action.type === "loaded") return loaded(action.scan);
  if (action.type === "failed") return { status: "error", message: action.message };
  if (state.status !== "ready") return state;

  switch (action.type) {
    case "activate":
      return move(state, action.id, "active");
    case "deactivate":
      return move(state, action.id, "inactive");
    case "activateMany":
      return activateMany(state, action.ids);
    case "move":
      return move(state, action.id, action.to, action.index);
    case "reorder":
      return { ...state, active: action.active };
    case "removeMissing":
      return { ...state, missing: state.missing.filter((id) => id !== action.id) };
    case "import":
      return replaceActive(state, action.active, action.missing);
    case "append":
      return appendActive(state, action.active, action.missing);
    case "saved":
      return { ...state, saved: action.ids };
    case "select":
      return { ...state, selected: action.id };
  }
}
