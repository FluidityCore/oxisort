import type { Divider } from "@/lib/types";
import { moveRow, rowsOf } from "@/state/dividers";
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

/**
 * The action for dropping `dragged` over `over` (a mod or divider row, or a
 * list's empty space), or `null` when the drop changes nothing.
 */
export function dropAction(dragged: string, over: string, lists: Lists): ModListAction | null {
  const from = listOf(dragged, lists);
  const to = listOf(over, lists);
  if (!from || !to || dragged === over) return null;

  const isDivider = lists.dividers.some((d) => d.id === dragged);
  if (to === "inactive") {
    return from === "active" && !isDivider ? { type: "move", id: dragged, to: "inactive" } : null;
  }
  const rows = rowsOf(lists.active, lists.dividers);
  const overIndex = rows.findIndex((row) => row.id === over);
  if (from === "inactive") {
    // Dropped on a divider, a mod joins the group right below it.
    const after = overIndex >= 0 && rows[overIndex].kind === "divider" ? 1 : 0;
    const at = overIndex < 0 ? rows.length : overIndex + after;
    const row = { kind: "mod" as const, id: dragged };
    return { type: "arrange", rows: [...rows.slice(0, at), row, ...rows.slice(at)] };
  }
  // Reorder within the active list: take the dragged row out and put it where `over` is.
  return { type: "arrange", rows: moveRow(rows, dragged, overIndex < 0 ? rows.length : overIndex) };
}
