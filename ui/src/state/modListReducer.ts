import type { TranslationPair } from "@/bindings";
import { insertTranslations } from "@/lib/translations";
import { isExpansion, isOfficial } from "@/lib/modActions";
import { sortMods, type InactiveSort, type StatsById } from "@/lib/modSort";
import type {
  Divider,
  ListNotes,
  Mod,
  ModNote,
  ModsById,
  NotesById,
  ScanResult,
} from "@/lib/types";
import {
  followAnchors,
  fromRows,
  rowsOf,
  sameDividers,
  stayAfterRemoval,
  type ActiveRow,
} from "@/state/dividers";

export type ReadyState = {
  status: "ready";
  scan: ScanResult;
  /** One mod per id: the first copy found, the same one the backend uses. */
  mods: ModsById;
  /** Every installed copy, only for ids installed more than once. */
  copies: Record<string, Mod[]>;
  /** A selected active copy has changed since the list was saved. */
  copiesChanged: boolean;
  active: string[];
  /** Kept ordered by `inactiveSort`, also as mods move in and out. */
  inactive: string[];
  inactiveSort: InactiveSort;
  /** Folder size and times per mod id; `null` until measured. */
  stats: StatsById | null;
  /** Ids in the active list that aren't installed. Kept, and saved, until removed. */
  missing: string[];
  /** What the game's file holds, as last read or saved; `null` if it can't be saved. */
  saved: string[] | null;
  /** Dividers of the active list, each after the mod right before it (`null`: the top). */
  dividers: Divider[];
  /** The dividers as last read or saved in Oxisort's config. */
  savedDividers: Divider[];
  /** Ids of the dividers whose mods are hidden, up to the next divider. */
  collapsed: string[];
  /** Color, tags and comment per mod. Saved as they are edited. */
  notes: NotesById;
  /** The mod last clicked: the one the details panel shows. */
  selected: string | null;
  /** Every selected mod, `selected` included. */
  selection: string[];
};

/** How a click changes the selection: replace it, toggle one mod, or extend to a range. */
export type SelectMode = "replace" | "toggle" | "range";

export type ModListState =
  { status: "loading" } | { status: "error"; message: string } | ReadyState;

export type ModListAction =
  | { type: "loading" }
  | { type: "loaded"; scan: ScanResult; sort: InactiveSort; notes: ListNotes }
  | { type: "failed"; message: string }
  | { type: "copies"; mods: Mod[] }
  | { type: "activate"; id: string }
  | { type: "deactivate"; id: string }
  /** Appends installed mods to the end of the active list, keeping inactive sorted. */
  | { type: "activateMany"; ids: string[] }
  /** Activates each pair's translation right after its target (see `pairsToAdd`). */
  | { type: "addTranslations"; pairs: TranslationPair[] }
  /** Drag and drop: into the active list at `index` (end if omitted), or out of it. */
  | { type: "move"; id: string; to: ListName; index?: number }
  /** A new order of the mods (e.g. sorted); dividers stay after their mod. */
  | { type: "reorder"; active: string[] }
  /** Drag and drop in the active list: its rows (mods and dividers) as they are now. */
  | { type: "arrange"; rows: ActiveRow[] }
  | { type: "addDivider"; id: string; name: string; placement: DividerPlacement }
  | { type: "renameDivider"; id: string; name: string }
  | { type: "removeDivider"; id: string }
  /** Collapses or expands a divider. */
  | { type: "toggleDivider"; id: string }
  /** The note of a mod as saved; an empty one clears it. */
  | { type: "setNote"; id: string; note: ModNote }
  | { type: "removeMissing"; id: string }
  /** Puts `to` where `from`, which isn't installed, was in the game's list. */
  | { type: "replaceMissing"; from: string; to: string }
  /** A mod list read from a file: its installed mods become the active list. */
  | { type: "import"; active: string[]; missing: string[] }
  /** A mod list read from a file: its new installed mods go to the end of the active list. */
  | { type: "append"; active: string[]; missing: string[] }
  | { type: "saved"; ids: string[]; dividers: Divider[] }
  /** Leaves only the official mods active (not the expansions too, if `removeExpansions`). */
  | { type: "clear"; removeExpansions: boolean }
  /** Goes back to the active list as last read or saved. */
  | { type: "restore" }
  | { type: "sortInactive"; sort: InactiveSort }
  /** Folder stats measured for `scan`; ignored if the game was scanned again since. */
  | { type: "stats"; scan: ScanResult; stats: StatsById }
  /** Moves selected mods out of the active list. */
  | { type: "deactivateMany"; ids: string[] }
  /** `order` is the ids as shown, so a range follows what the user sees. */
  | { type: "select"; id: string; mode?: SelectMode; order?: string[] };

export type ListName = "active" | "inactive";

/** Where a new divider goes: right above or below a mod, or at the end of the list. */
export type DividerPlacement = { above: string } | { below: string } | "end";

export const initialModListState: ModListState = { status: "loading" };

/** Moves `id` to `to`, keeping the inactive list in its sort order. */
function move(state: ReadyState, id: string, to: ListName, index?: number): ReadyState {
  const active = state.active.filter((other) => other !== id);
  const inactive = state.inactive.filter((other) => other !== id);
  const dividers = leaving(state, [id]);
  if (to === "inactive") {
    return { ...state, active, dividers, inactive: sortInactive(state, [...inactive, id]) };
  }
  const at = Math.min(Math.max(index ?? active.length, 0), active.length);
  const next = [...active.slice(0, at), id, ...active.slice(at)];
  return { ...state, active: next, dividers, inactive };
}

/** The dividers once `ids` leave the active list: each stays where it was. */
function leaving(state: ReadyState, ids: string[]): Divider[] {
  return stayAfterRemoval(state.dividers, state.active, new Set(ids));
}

function arrange(state: ReadyState, rows: ActiveRow[]): ReadyState {
  const { active, dividers } = fromRows(rows, state.dividers);
  const placed = new Set(active);
  return { ...state, active, dividers, inactive: state.inactive.filter((id) => !placed.has(id)) };
}

function addDivider(
  state: ReadyState,
  id: string,
  name: string,
  placement: DividerPlacement,
): ReadyState {
  const rows = rowsOf(state.active, state.dividers);
  const modAt = (anchor: string) =>
    rows.findIndex((row) => row.kind === "mod" && row.id === anchor);
  let at = rows.length;
  if (placement !== "end") {
    at = "above" in placement ? modAt(placement.above) : modAt(placement.below) + 1;
  }
  if (at < 0 || at > rows.length) at = rows.length;
  const added = [...state.dividers, { id, name, after_mod_id: null }];
  const row: ActiveRow = { kind: "divider", id };
  const next = fromRows([...rows.slice(0, at), row, ...rows.slice(at)], added);
  return { ...state, dividers: next.dividers };
}

function removeDivider(state: ReadyState, id: string): ReadyState {
  return {
    ...state,
    dividers: state.dividers.filter((divider) => divider.id !== id),
    collapsed: state.collapsed.filter((other) => other !== id),
  };
}

function toggleDivider(state: ReadyState, id: string): ReadyState {
  const collapsed = state.collapsed.includes(id)
    ? state.collapsed.filter((other) => other !== id)
    : [...state.collapsed, id];
  return { ...state, collapsed };
}

function setNote(state: ReadyState, id: string, note: ModNote): ReadyState {
  const others = Object.fromEntries(Object.entries(state.notes).filter(([other]) => other !== id));
  const empty = note.color === null && note.tags.length === 0 && note.comment === "";
  const next = { ...state, notes: empty ? others : { ...others, [id]: note } };
  return { ...next, inactive: sortInactive(next, state.inactive) };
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

function addTranslations(state: ReadyState, pairs: TranslationPair[]): ReadyState {
  const added = new Set(pairs.map((pair) => pair.translation_mod_id));
  return {
    ...state,
    active: insertTranslations(state.active, pairs),
    inactive: state.inactive.filter((id) => !added.has(id)),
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

/** Keeps only the official mods active, in their order, and drops the missing ones. */
function clear(state: ReadyState, removeExpansions: boolean): ReadyState {
  const keep = (id: string) =>
    isOfficial(state.mods[id]) && !(removeExpansions && isExpansion(state.mods[id]));
  const next = deactivateMany(
    state,
    state.active.filter((id) => !keep(id)),
  );
  return { ...next, missing: [] };
}

/** The active list, missing ids and dividers as last read or saved. */
function restore(state: ReadyState): ReadyState {
  if (!state.saved) return state;
  const active = state.saved.filter((id) => id in state.mods);
  const missing = unique(state.saved.filter((id) => !(id in state.mods)));
  const inactive = inactiveFor(state, active);
  return { ...state, active, missing, inactive, dividers: state.savedDividers };
}

function deactivateMany(state: ReadyState, ids: string[]): ReadyState {
  const moved = new Set(ids);
  const active = state.active.filter((id) => !moved.has(id));
  const added = state.active.filter((id) => moved.has(id));
  const inactive = sortInactive(state, [...state.inactive, ...added]);
  return { ...state, active, dividers: leaving(state, ids), inactive };
}

/** Ids between `from` and `to` in `order`, both included; `null` if either isn't there. */
function rangeBetween(order: string[], from: string | null, to: string): string[] | null {
  const start = from === null ? -1 : order.indexOf(from);
  const end = order.indexOf(to);
  if (start < 0 || end < 0) return null;
  return order.slice(Math.min(start, end), Math.max(start, end) + 1);
}

function select(state: ReadyState, id: string, mode: SelectMode, order: string[]): ReadyState {
  if (mode === "toggle") {
    const on = state.selection.includes(id);
    const selection = on
      ? state.selection.filter((other) => other !== id)
      : [...state.selection, id];
    return { ...state, selected: id, selection };
  }
  const range = mode === "range" ? rangeBetween(order, state.selected, id) : null;
  return { ...state, selected: id, selection: range ?? [id] };
}

/** The selected mods of `list`, in that list's order. */
export function selectedIn(state: ReadyState, list: ListName): string[] {
  const chosen = new Set(state.selection);
  return state[list].filter((id) => chosen.has(id));
}

function sortInactive(state: ReadyState, ids: string[], sort = state.inactiveSort): string[] {
  return sortMods(ids, state.mods, state, sort);
}

export function indexMods(scanned: Mod[]): { mods: ModsById; copies: Record<string, Mod[]> } {
  const all: Record<string, Mod[]> = {};
  for (const mod of scanned) (all[mod.id.id] ??= []).push(mod);
  const mods = Object.fromEntries(Object.entries(all).map(([id, list]) => [id, list[0]]));
  const copies = Object.fromEntries(Object.entries(all).filter(([, list]) => list.length > 1));
  return { mods, copies };
}

/** `active` in its order; every other installed mod goes inactive. */
function replaceActive(state: ReadyState, ids: string[], missing: string[]): ReadyState {
  const active = ids.filter((id) => id in state.mods);
  const dividers = followAnchors(state.dividers, state.active, active);
  const inactive = inactiveFor(state, active);
  return { ...state, active, dividers, inactive, missing: unique(missing) };
}

/** `to` after the last mod still active that came before `from` in the game's list. */
function replaceMissing(state: ReadyState, from: string, to: string): ReadyState {
  if (!state.missing.includes(from) || !(to in state.mods)) return state;
  const active = state.active.filter((id) => id !== to);
  const listed = state.scan.active ?? [];
  const at = listed.indexOf(from);
  const before = listed
    .slice(0, Math.max(at, 0))
    .reverse()
    .find((id) => active.includes(id));
  const index = at < 0 ? active.length : before === undefined ? 0 : active.indexOf(before) + 1;
  active.splice(index, 0, to);
  const missing = state.missing.filter((id) => id !== from);
  return replaceActive(state, active, missing);
}

function unique(ids: string[]): string[] {
  return [...new Set(ids)];
}

/** Installed mods not in `active`, in the inactive sort order. */
function inactiveFor(state: SortContext, active: string[]): string[] {
  const activeSet = new Set(active);
  const ids = Object.keys(state.mods).filter((id) => !activeSet.has(id));
  return sortMods(ids, state.mods, state, state.inactiveSort);
}

type SortContext = Pick<ReadyState, "mods" | "stats" | "notes" | "inactiveSort">;

function loaded(scan: ScanResult, sort: InactiveSort, notes: ListNotes): ReadyState {
  const { mods, copies } = indexMods(scan.report.mods);
  // Without the game's own list, every scanned mod starts active.
  const active = scan.active ? scan.active.filter((id) => id in mods) : Object.keys(mods);
  const context = { mods, stats: null, notes: notes.mods, inactiveSort: sort };
  const inactive = inactiveFor(context, active);
  const missing = missingActive(scan);
  const dividers = anchoredToActive(notes.dividers, active);
  return {
    status: "ready",
    scan,
    mods,
    copies,
    copiesChanged: false,
    active,
    inactive,
    inactiveSort: sort,
    stats: null,
    missing,
    dividers,
    savedDividers: dividers,
    collapsed: [],
    notes: notes.mods,
    saved: scan.active ? [...active, ...missing] : null,
    selected: active[0] ?? null,
    selection: active.slice(0, 1),
  };
}

/** Dividers read from the config, those whose mod isn't active any more moved to the top. */
function anchoredToActive(dividers: Divider[], active: string[]): Divider[] {
  const known = new Set(active);
  return dividers.map((divider) =>
    divider.after_mod_id === null || known.has(divider.after_mod_id)
      ? divider
      : { ...divider, after_mod_id: null },
  );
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
  const listChanged = saved.length !== current.length || saved.some((id, i) => id !== current[i]);
  return listChanged || state.copiesChanged || !sameDividers(state.dividers, state.savedDividers);
}

function withCopies(state: ReadyState, scanned: Mod[]): ReadyState {
  const indexed = indexMods(scanned);
  const changed = state.active.some((id) => state.mods[id]?.path !== indexed.mods[id]?.path);
  const scan = { ...state.scan, report: { ...state.scan.report, mods: scanned } };
  const next = {
    ...state,
    ...indexed,
    // Consumers keyed by the active list must revalidate the selected copies.
    active: [...state.active],
    scan,
    stats: null,
    copiesChanged: state.copiesChanged || changed,
  };
  return { ...next, inactive: sortInactive(next, state.inactive) };
}

function withStats(state: ReadyState, stats: StatsById): ReadyState {
  const next = { ...state, stats };
  return { ...next, inactive: sortInactive(next, state.inactive) };
}

export function modListReducer(state: ModListState, action: ModListAction): ModListState {
  if (action.type === "loading") return { status: "loading" };
  if (action.type === "loaded") return loaded(action.scan, action.sort, action.notes);
  if (action.type === "failed") return { status: "error", message: action.message };
  if (state.status !== "ready") return state;

  switch (action.type) {
    case "copies":
      return withCopies(state, action.mods);
    case "activate":
      return move(state, action.id, "active");
    case "deactivate":
      return move(state, action.id, "inactive");
    case "activateMany":
      return activateMany(state, action.ids);
    case "addTranslations":
      return addTranslations(state, action.pairs);
    case "move":
      return move(state, action.id, action.to, action.index);
    case "reorder":
      return {
        ...state,
        active: action.active,
        dividers: followAnchors(state.dividers, state.active, action.active),
      };
    case "arrange":
      return arrange(state, action.rows);
    case "addDivider":
      return addDivider(state, action.id, action.name, action.placement);
    case "renameDivider":
      return {
        ...state,
        dividers: state.dividers.map((d) => (d.id === action.id ? { ...d, name: action.name } : d)),
      };
    case "removeDivider":
      return removeDivider(state, action.id);
    case "toggleDivider":
      return toggleDivider(state, action.id);
    case "setNote":
      return setNote(state, action.id, action.note);
    case "removeMissing":
      return { ...state, missing: state.missing.filter((id) => id !== action.id) };
    case "replaceMissing":
      return replaceMissing(state, action.from, action.to);
    case "import":
      return replaceActive(state, action.active, action.missing);
    case "append":
      return appendActive(state, action.active, action.missing);
    case "saved":
      return { ...state, saved: action.ids, savedDividers: action.dividers, copiesChanged: false };
    case "clear":
      return clear(state, action.removeExpansions);
    case "restore":
      return restore(state);
    case "sortInactive":
      return {
        ...state,
        inactiveSort: action.sort,
        inactive: sortInactive(state, state.inactive, action.sort),
      };
    case "stats":
      return action.scan === state.scan ? withStats(state, action.stats) : state;
    case "deactivateMany":
      return deactivateMany(state, action.ids);
    case "select":
      return select(state, action.id, action.mode ?? "replace", action.order ?? []);
  }
}
