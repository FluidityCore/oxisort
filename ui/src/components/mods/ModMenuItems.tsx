import type { Dispatch } from "react";

import { ContextMenuItem, ContextMenuSeparator } from "@/components/ui/context-menu";
import { copyText } from "@/lib/clipboard";
import { isDeletable, isWorkshop, modsOf, urlsText } from "@/lib/modActions";
import { newDividerId } from "@/state/dividers";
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
  /** Opens the color, tags and comment of this mod for editing. */
  onEditNotes: (id: string) => void;
  onUpdateGit: (id: string) => void;
  gitIds: string[];
  gitUpdating: boolean;
  /** Whether the game's textures can be optimized, so the menu offers it. */
  texturesSupported: boolean;
  onOptimizeTextures: (ids: string[]) => void;
  /** Asks to delete the optimized textures of these mods. */
  onCleanTextures: (ids: string[]) => void;
};

type ModMenuItemsProps = ModMenuActions & {
  state: ReadyState;
  dispatch: Dispatch<ModListAction>;
};

function plural(count: number, one: string, many: string): string {
  return count === 1 ? one : many;
}

/** Adds a divider right above or below a mod of the active list. */
function DividerItems({ id, dispatch }: { id: string; dispatch: Dispatch<ModListAction> }) {
  const add = (placement: { above: string } | { below: string }) =>
    dispatch({ type: "addDivider", id: newDividerId(), name: "New divider", placement });
  return (
    <>
      <ContextMenuItem onSelect={() => add({ above: id })}>Add divider above</ContextMenuItem>
      <ContextMenuItem onSelect={() => add({ below: id })}>Add divider below</ContextMenuItem>
    </>
  );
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
      {single && (
        <ContextMenuItem onSelect={() => actions.onEditNotes(ids[0])}>Notes…</ContextMenuItem>
      )}
      {single && actions.gitIds.includes(ids[0]) && (
        <ContextMenuItem
          disabled={actions.gitUpdating}
          onSelect={() => actions.onUpdateGit(ids[0])}
        >
          Update from Git
        </ContextMenuItem>
      )}
      <ContextMenuSeparator />
      {actions.texturesSupported && ids.length > 0 && (
        <>
          <ContextMenuItem onSelect={() => actions.onOptimizeTextures(ids)}>
            Optimize textures
          </ContextMenuItem>
          <ContextMenuItem onSelect={() => actions.onCleanTextures(ids)}>
            Delete optimized textures…
          </ContextMenuItem>
          <ContextMenuSeparator />
        </>
      )}
      {single && active.length === 1 && <DividerItems id={ids[0]} dispatch={dispatch} />}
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
