import type { Dispatch } from "react";

import { ContextMenuItem, ContextMenuSeparator } from "@/components/ui/context-menu";
import { copyText } from "@/lib/clipboard";
import { isDeletable, isWorkshop, modsOf, urlsText } from "@/lib/modActions";
import { selectedIn, type ModListAction, type ReadyState } from "@/state/modListReducer";

export type ModMenuActions = {
  onOpenFolder: (id: string) => void;
  onOpenUrl: (id: string) => void;
  /** Asks to delete these mods (the ones that can be). */
  onDelete: (ids: string[]) => void;
  /** Asks to unsubscribe from these Workshop mods. */
  onUnsubscribe: (ids: string[]) => void;
  /** Opens the rule editor for this mod. */
  onEditRules: (id: string) => void;
};

type ModMenuItemsProps = ModMenuActions & {
  state: ReadyState;
  dispatch: Dispatch<ModListAction>;
};

function plural(count: number, one: string, many: string): string {
  return count === 1 ? one : many;
}

/** The actions for the selected mods; each one shows only when it applies. */
export function ModMenuItems({ state, dispatch, ...actions }: ModMenuItemsProps) {
  const ids = state.selection.filter((id) => id in state.mods);
  const mods = modsOf(ids, state.mods);
  const urls = urlsText(ids, state.mods);
  const single = mods.length === 1 ? mods[0] : null;
  const inactive = selectedIn(state, "inactive");
  const active = selectedIn(state, "active");
  const deletable = mods.filter(isDeletable).map((mod) => mod.id.id);
  const subscribed = mods.filter(isWorkshop).map((mod) => mod.id.id);

  return (
    <>
      <ContextMenuItem
        onSelect={() => void copyText(ids.join("\n"), plural(ids.length, "id", "ids"))}
      >
        {plural(ids.length, "Copy id", "Copy ids")}
      </ContextMenuItem>
      {urls && (
        <ContextMenuItem onSelect={() => void copyText(urls, "URLs")}>
          {plural(urls.split("\n").length, "Copy URL", "Copy URLs")}
        </ContextMenuItem>
      )}
      {single && (
        <ContextMenuItem onSelect={() => actions.onOpenFolder(ids[0])}>Open folder</ContextMenuItem>
      )}
      {single?.url && (
        <ContextMenuItem onSelect={() => actions.onOpenUrl(ids[0])}>Open web page</ContextMenuItem>
      )}
      {single && (
        <ContextMenuItem onSelect={() => actions.onEditRules(ids[0])}>Edit rules…</ContextMenuItem>
      )}
      <ContextMenuSeparator />
      {inactive.length > 0 && (
        <ContextMenuItem onSelect={() => dispatch({ type: "activateMany", ids: inactive })}>
          Activate
        </ContextMenuItem>
      )}
      {active.length > 0 && (
        <ContextMenuItem onSelect={() => dispatch({ type: "deactivateMany", ids: active })}>
          Deactivate
        </ContextMenuItem>
      )}
      {(deletable.length > 0 || subscribed.length > 0) && <ContextMenuSeparator />}
      {subscribed.length > 0 && (
        <ContextMenuItem
          className="text-destructive focus:text-destructive"
          onSelect={() => actions.onUnsubscribe(subscribed)}
        >
          Unsubscribe…
        </ContextMenuItem>
      )}
      {deletable.length > 0 && (
        <ContextMenuItem
          className="text-destructive focus:text-destructive"
          onSelect={() => actions.onDelete(deletable)}
        >
          Delete…
        </ContextMenuItem>
      )}
    </>
  );
}
