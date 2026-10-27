import type { ListName } from "@/state/modListReducer";

/** Marks a list's panel, which is what takes the keyboard focus. */
export const LIST_ATTRIBUTE = "data-list";
/** Marks the search field of a list's panel. */
export const SEARCH_ATTRIBUTE = "data-list-search";

export function listElement(list: ListName): HTMLElement | null {
  return document.querySelector<HTMLElement>(`[${LIST_ATTRIBUTE}="${list}"]`);
}

/** Whether keys pressed on `target` are text being typed. */
export function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || target.closest("input, textarea, select") !== null;
}

/** Whether `target` handles Enter and Space itself (a button, a link or a menu item). */
export function isControlTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.closest("button, a, [role='menuitem']") !== null;
}

/** Focuses the search of the list that has the focus, or else of the active list. */
export function focusSearch(): void {
  const focused = document.activeElement?.closest<HTMLElement>(`[${LIST_ATTRIBUTE}]`);
  const panel = focused ?? listElement("active");
  const input = panel?.querySelector<HTMLInputElement>(`[${SEARCH_ATTRIBUTE}]`);
  input?.focus();
  input?.select();
}

/** Whether a modal dialog or a menu is open, which shortcuts must leave alone. */
export function overlayOpen(): boolean {
  return document.querySelector("[role='dialog'], [role='alertdialog'], [role='menu']") !== null;
}
