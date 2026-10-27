import { useRef, type KeyboardEvent } from "react";

import { LIST_ATTRIBUTE, isControlTarget, isTypingTarget, listElement } from "@/lib/listFocus";
import type { ListName, SelectMode } from "@/state/modListReducer";

/** What the list keys do to the mods; the rest is the panel's own state. */
export type ListKeyActions = {
  /** The mod last selected: where Up and Down start from. */
  selected: string | null;
  /** Moves these mods to the other list. */
  onMove: (ids: string[]) => void;
  /** Asks to delete these mods. */
  onDelete: (ids: string[]) => void;
};

type ListKeysOptions = ListKeyActions & {
  list: ListName;
  /** The ids as shown, top to bottom. */
  order: string[];
  selection: ReadonlySet<string>;
  onSelect: (id: string, mode: SelectMode, order: string[]) => void;
  scrollTo: (id: string) => void;
};

/** The list an arrow key points to: Left goes to the inactive list, Right to the active one. */
function listToward(list: ListName, key: string): ListName | null {
  if (key === "ArrowLeft" && list === "active") return "inactive";
  if (key === "ArrowRight" && list === "inactive") return "active";
  return null;
}

/** The mod `offset` rows from `selected`; with nothing selected, the first (or last going up). */
function stepTarget(order: string[], selected: string | null, offset: number): string | undefined {
  const index = selected === null ? -1 : order.indexOf(selected);
  if (index < 0) return offset < 0 ? order[order.length - 1] : order[0];
  return order[Math.min(Math.max(index + offset, 0), order.length - 1)];
}

/** The mod to keep selected after `moved` leave: the one after them, else the one before. */
function stayingAfter(order: string[], moved: string[]): string | undefined {
  const leaving = new Set(moved);
  const staying = order.filter((id) => !leaving.has(id));
  const last = Math.max(...moved.map((id) => order.indexOf(id)));
  return order.slice(last + 1).find((id) => !leaving.has(id)) ?? staying[staying.length - 1];
}

/**
 * Keyboard control of one mod list, as props for its panel: Up and Down move
 * the selection (Shift extends it), Enter and Space move the selected mods to
 * the other list, Left and Right switch lists and Delete asks to delete. Keys
 * typed in a field, or on a button, are left alone.
 */
export function useListKeys(options: ListKeysOptions) {
  const { list, order, selected, selection, onSelect } = options;
  // The end of a Shift range that stays put while the other end moves.
  const anchor = useRef<string | null>(null);
  const selectedHere = () => order.filter((id) => selection.has(id));

  const step = (offset: number, extend: boolean) => {
    const target = stepTarget(order, selected, offset);
    if (target === undefined) return;
    const start =
      anchor.current !== null && selection.has(anchor.current) ? anchor.current : selected;
    anchor.current = extend && start !== null ? start : null;
    // A range runs from the selected mod, so the anchor is selected first.
    if (anchor.current !== null) onSelect(anchor.current, "replace", order);
    onSelect(target, anchor.current !== null ? "range" : "replace", order);
    options.scrollTo(target);
  };

  const moveSelected = (panel: HTMLElement) => {
    const ids = selectedHere();
    if (ids.length === 0) return;
    const staying = stayingAfter(order, ids);
    options.onMove(ids);
    if (staying !== undefined) onSelect(staying, "replace", order);
    // The focused row leaves this list; the panel keeps the keys working.
    panel.focus();
  };

  const switchTo = (other: ListName) => {
    const panel = listElement(other);
    if (!panel) return;
    panel.focus();
    if (panel.querySelector("[data-selected='true']")) return;
    const first = panel.querySelector<HTMLElement>("[data-mod-id]")?.dataset.modId;
    if (first) onSelect(first, "replace", order);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (isTypingTarget(event.target) || isControlTarget(event.target)) return;
    const { key } = event;
    if (key === "ArrowUp" || key === "ArrowDown") step(key === "ArrowUp" ? -1 : 1, event.shiftKey);
    else if (key === "Enter" || key === " ") moveSelected(event.currentTarget);
    else if (key === "Delete") options.onDelete(selectedHere());
    else if (key === "ArrowLeft" || key === "ArrowRight") {
      const other = listToward(list, key);
      if (other) switchTo(other);
    } else return;
    event.preventDefault();
  };

  return { tabIndex: -1, onKeyDown, [LIST_ATTRIBUTE]: list };
}
