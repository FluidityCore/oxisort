import type { ModsById, ScanResult } from "@/lib/types";

export type ModListState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | {
      status: "ready";
      scan: ScanResult;
      mods: ModsById;
      active: string[];
      inactive: string[];
      selected: string | null;
    };

export type ModListAction =
  | { type: "loading" }
  | { type: "loaded"; scan: ScanResult }
  | { type: "failed"; message: string }
  | { type: "activate"; id: string }
  | { type: "deactivate"; id: string }
  | { type: "reorder"; active: string[] }
  | { type: "select"; id: string };

export const initialModListState: ModListState = { status: "loading" };

function byName(mods: ModsById) {
  return (a: string, b: string) => mods[a].name.localeCompare(mods[b].name);
}

function loaded(scan: ScanResult): ModListState {
  const mods: ModsById = Object.fromEntries(scan.report.mods.map((m) => [m.id.id, m]));
  // Without the game's own list, every scanned mod starts active.
  const active = scan.active ? scan.active.filter((id) => id in mods) : Object.keys(mods);
  const activeSet = new Set(active);
  const inactive = Object.keys(mods)
    .filter((id) => !activeSet.has(id))
    .sort(byName(mods));
  return { status: "ready", scan, mods, active, inactive, selected: active[0] ?? null };
}

/** Ids in the game's active list that aren't installed. */
export function missingActive(scan: ScanResult): string[] {
  const installed = new Set(scan.report.mods.map((m) => m.id.id));
  return (scan.active ?? []).filter((id) => !installed.has(id));
}

export function modListReducer(state: ModListState, action: ModListAction): ModListState {
  if (action.type === "loading") return { status: "loading" };
  if (action.type === "loaded") return loaded(action.scan);
  if (action.type === "failed") return { status: "error", message: action.message };
  if (state.status !== "ready") return state;

  switch (action.type) {
    case "activate":
      return {
        ...state,
        active: [...state.active, action.id],
        inactive: state.inactive.filter((id) => id !== action.id),
      };
    case "deactivate":
      return {
        ...state,
        active: state.active.filter((id) => id !== action.id),
        inactive: [...state.inactive, action.id].sort(byName(state.mods)),
      };
    case "reorder":
      return { ...state, active: action.active };
    case "select":
      return { ...state, selected: action.id };
  }
}
