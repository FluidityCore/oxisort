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
  /** The game's active list as last read or saved; `null` if it can't be saved. */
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
  /** Drag and drop: into the active list at `index` (end if omitted), or out of it. */
  | { type: "move"; id: string; to: ListName; index?: number }
  | { type: "reorder"; active: string[] }
  /** A mod list read from a file: these installed mods become the active list. */
  | { type: "import"; active: string[] }
  | { type: "saved"; active: string[] }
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
function replaceActive(state: ReadyState, ids: string[]): ReadyState {
  const active = ids.filter((id) => id in state.mods);
  return { ...state, active, inactive: inactiveFor(state.mods, active) };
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
  const saved = scan.active ? active : null;
  return {
    status: "ready",
    scan,
    mods,
    copies,
    active,
    inactive,
    saved,
    selected: active[0] ?? null,
  };
}

/** Ids in the game's active list that aren't installed. */
export function missingActive(scan: ScanResult): string[] {
  const installed = new Set(scan.report.mods.map((m) => m.id.id));
  return (scan.active ?? []).filter((id) => !installed.has(id));
}

/** Whether the active list differs from what the game has saved. */
export function hasUnsavedChanges(state: ModListState): boolean {
  if (state.status !== "ready" || !state.saved) return false;
  const { saved, active } = state;
  return saved.length !== active.length || saved.some((id, i) => id !== active[i]);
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
    case "move":
      return move(state, action.id, action.to, action.index);
    case "reorder":
      return { ...state, active: action.active };
    case "import":
      return replaceActive(state, action.active);
    case "saved":
      return { ...state, saved: action.active };
    case "select":
      return { ...state, selected: action.id };
  }
}
