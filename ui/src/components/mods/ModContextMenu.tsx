import type { Dispatch, MouseEvent, ReactNode } from "react";

import { ModMenuItems, type ModMenuActions } from "@/components/mods/ModMenuItems";
import { ContextMenu, ContextMenuContent, ContextMenuTrigger } from "@/components/ui/context-menu";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

type ModContextMenuProps = ModMenuActions & {
  state: ReadyState;
  dispatch: Dispatch<ModListAction>;
  children: ReactNode;
};

/** The mod a right-click landed on, if it was on a row. */
function rowId(event: MouseEvent): string | null {
  const row = event.target instanceof Element ? event.target.closest("[data-mod-id]") : null;
  return row instanceof HTMLElement ? (row.dataset.modId ?? null) : null;
}

/**
 * One context menu for every row of both lists. It acts on the selection if the
 * clicked row is in it, otherwise it selects that row first.
 */
export function ModContextMenu({ state, dispatch, children, ...actions }: ModContextMenuProps) {
  const onContextMenu = (event: MouseEvent) => {
    const id = rowId(event);
    if (id === null) event.preventDefault();
    else if (!state.selection.includes(id)) dispatch({ type: "select", id });
  };

  return (
    <ContextMenu>
      <ContextMenuTrigger asChild onContextMenu={onContextMenu}>
        <div className="contents">{children}</div>
      </ContextMenuTrigger>
      <ContextMenuContent>
        <ModMenuItems state={state} dispatch={dispatch} {...actions} />
      </ContextMenuContent>
    </ContextMenu>
  );
}
