import type { ListName, ModListAction } from "@/state/modListReducer";

/** Droppable id for a list's empty space, so drops work on empty lists too. */
export function dropZoneId(list: ListName): string {
  return `${list}-drop`;
}

type Lists = { active: string[]; inactive: string[] };

function listOf(id: string, lists: Lists): ListName | null {
  if (id === dropZoneId("active") || lists.active.includes(id)) return "active";
  if (id === dropZoneId("inactive") || lists.inactive.includes(id)) return "inactive";
  return null;
}

/**
 * The action for dropping `dragged` over `over` (a mod row or a list's empty
 * space), or `null` when the drop changes nothing.
 */
export function dropAction(dragged: string, over: string, lists: Lists): ModListAction | null {
  const from = listOf(dragged, lists);
  const to = listOf(over, lists);
  if (!from || !to || dragged === over) return null;

  if (to === "inactive") {
    return from === "active" ? { type: "move", id: dragged, to: "inactive" } : null;
  }
  const overIndex = lists.active.indexOf(over);
  if (from === "inactive") {
    return {
      type: "move",
      id: dragged,
      to: "active",
      index: overIndex < 0 ? undefined : overIndex,
    };
  }
  // Reorder within the active list: take the dragged mod out and put it where `over` is.
  const without = lists.active.filter((id) => id !== dragged);
  const at = overIndex < 0 ? without.length : overIndex;
  return { type: "reorder", active: [...without.slice(0, at), dragged, ...without.slice(at)] };
}
