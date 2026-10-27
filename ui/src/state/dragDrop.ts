import type { Divider } from "@/lib/types";
import { rowsOf, type ActiveRow } from "@/state/dividers";
import type { ListName, ModListAction } from "@/state/modListReducer";

/** Droppable id for a list's empty space, so drops work on empty lists too. */
export function dropZoneId(list: ListName): string {
  return `${list}-drop`;
}

type Lists = { active: string[]; inactive: string[]; dividers: Divider[] };

function listOf(id: string, lists: Lists): ListName | null {
  const inActive = lists.active.includes(id) || lists.dividers.some((d) => d.id === id);
  if (id === dropZoneId("active") || inActive) return "active";
  if (id === dropZoneId("inactive") || lists.inactive.includes(id)) return "inactive";
  return null;
}

type Drop = { dragged: string; over: string };

/**
 * The mods a drag of `dragged` moves: the selected mods of its list when it is
 * one of them (in list order), otherwise just the row itself.
 */
export function draggedRows(dragged: string, selection: string[], lists: Lists): string[] {
  const list = listOf(dragged, lists);
  if (!list || !selection.includes(dragged)) return [dragged];
  const chosen = new Set(selection);
  return lists[list].filter((id) => chosen.has(id));
}

/**
 * Where the moved rows go among `rest` (the active rows without them): next to
 * `over`, or at the end for the list's empty space. Dragging down lands after
 * `over`, dragging up before it; a divider takes a dropped inactive mod below it.
 */
function insertionPoint(rows: ActiveRow[], rest: ActiveRow[], from: ListName, args: Drop): number {
  const overIndex = rows.findIndex((row) => row.id === args.over);
  if (overIndex < 0) return rest.length;
  const at = rest.findIndex((row) => row.id === args.over);
  if (from === "inactive") return at + (rows[overIndex].kind === "divider" ? 1 : 0);
  return at + (rows.findIndex((row) => row.id === args.dragged) < overIndex ? 1 : 0);
}

function arrangeIntoActive(moved: string[], from: ListName, drop: Drop, lists: Lists) {
  const rows = rowsOf(lists.active, lists.dividers);
  const movedSet = new Set(moved);
  const rest = rows.filter((row) => !movedSet.has(row.id));
  const picked =
    from === "active"
      ? rows.filter((row) => movedSet.has(row.id))
      : moved.map((id): ActiveRow => ({ kind: "mod", id }));
  const at = insertionPoint(rows, rest, from, drop);
  return { type: "arrange" as const, rows: [...rest.slice(0, at), ...picked, ...rest.slice(at)] };
}

/**
 * The action for dropping `dragged` over `over` (a mod or divider row, or a
 * list's empty space), or `null` when the drop changes nothing. Dragging one
 * of several `selection`ed mods moves all of them, keeping their order.
 */
export function dropAction(
  dragged: string,
  over: string,
  lists: Lists,
  selection: string[] = [],
): ModListAction | null {
  const from = listOf(dragged, lists);
  const to = listOf(over, lists);
  if (!from || !to || dragged === over) return null;

  const moved = draggedRows(dragged, selection, lists);
  if (moved.includes(over)) return null;
  const isDivider = lists.dividers.some((d) => d.id === dragged);
  if (to === "inactive") {
    if (from !== "active" || isDivider) return null;
    return moved.length > 1
      ? { type: "deactivateMany", ids: moved }
      : { type: "move", id: dragged, to: "inactive" };
  }
  return arrangeIntoActive(moved, from, { dragged, over }, lists);
}
