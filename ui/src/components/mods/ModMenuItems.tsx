import type { Dispatch } from "react";
import { useTranslation } from "react-i18next";

import { ModOptionsMenu, type ModOptionsMenuActions } from "@/components/mods/ModOptionsMenu";
import { ContextMenuItem, ContextMenuSeparator } from "@/components/ui/context-menu";
import { useEditorConfigured } from "@/hooks/useExternalEditor";
import { copyText } from "@/lib/clipboard";
import { isDeletable, isWorkshop, modsOf, urlsText } from "@/lib/modActions";
import { newDividerId } from "@/state/dividers";
import { selectedIn, type ModListAction, type ReadyState } from "@/state/modListReducer";

export type ModMenuActions = {
  onOpenFolder: (id: string) => void;
  onOpenUrl: (id: string) => void;
  /** Opens the mod's folder in the text editor. */
  onOpenInEditor: (id: string) => void;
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
  /** The delete and convert options of the "Delete and convert" submenu. */
  modOptions: ModOptionsMenuActions;
};

type ModMenuItemsProps = ModMenuActions & {
  state: ReadyState;
  dispatch: Dispatch<ModListAction>;
};

/** Adds a divider right above or below a mod of the active list. */
function DividerItems({ id, dispatch }: { id: string; dispatch: Dispatch<ModListAction> }) {
  const { t } = useTranslation();
  const add = (placement: { above: string } | { below: string }) =>
    dispatch({
      type: "addDivider",
      id: newDividerId(),
      name: t("mods.divider.newName"),
      placement,
    });
  return (
    <>
      <ContextMenuItem onSelect={() => add({ above: id })}>
        {t("mods.menu.addDividerAbove")}
      </ContextMenuItem>
      <ContextMenuItem onSelect={() => add({ below: id })}>
        {t("mods.menu.addDividerBelow")}
      </ContextMenuItem>
    </>
  );
}

/** The actions for the selected mods; each one shows only when it applies. */
export function ModMenuItems({ state, dispatch, ...actions }: ModMenuItemsProps) {
  const { t } = useTranslation();
  const editorConfigured = useEditorConfigured();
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
        onSelect={() =>
          void copyText(ids.join("\n"), t("mods.menu.copiedId", { count: ids.length }))
        }
      >
        {t("mods.menu.copyId", { count: ids.length })}
      </ContextMenuItem>
      {urls && (
        <ContextMenuItem onSelect={() => void copyText(urls, t("mods.menu.copiedUrls"))}>
          {t("mods.menu.copyUrl", { count: urls.split("\n").length })}
        </ContextMenuItem>
      )}
      {single && (
        <ContextMenuItem onSelect={() => actions.onOpenFolder(ids[0])}>
          {t("mods.menu.openFolder")}
        </ContextMenuItem>
      )}
      {single && editorConfigured && (
        <ContextMenuItem onSelect={() => actions.onOpenInEditor(ids[0])}>
          {t("editor.openInEditor")}
        </ContextMenuItem>
      )}
      {single?.url && (
        <ContextMenuItem onSelect={() => actions.onOpenUrl(ids[0])}>
          {t("mods.menu.openWebPage")}
        </ContextMenuItem>
      )}
      {single && (
        <ContextMenuItem onSelect={() => actions.onEditRules(ids[0])}>
          {t("mods.menu.editRules")}
        </ContextMenuItem>
      )}
      {single && (
        <ContextMenuItem onSelect={() => actions.onEditNotes(ids[0])}>
          {t("mods.menu.notes")}
        </ContextMenuItem>
      )}
      {single && actions.gitIds.includes(ids[0]) && (
        <ContextMenuItem
          disabled={actions.gitUpdating}
          onSelect={() => actions.onUpdateGit(ids[0])}
        >
          {t("mods.menu.updateGit")}
        </ContextMenuItem>
      )}
      <ContextMenuSeparator />
      {actions.texturesSupported && ids.length > 0 && (
        <>
          <ContextMenuItem onSelect={() => actions.onOptimizeTextures(ids)}>
            {t("mods.menu.optimizeTextures")}
          </ContextMenuItem>
          <ContextMenuItem onSelect={() => actions.onCleanTextures(ids)}>
            {t("mods.menu.cleanTextures")}
          </ContextMenuItem>
          <ContextMenuSeparator />
        </>
      )}
      {single && active.length === 1 && <DividerItems id={ids[0]} dispatch={dispatch} />}
      {inactive.length > 0 && (
        <ContextMenuItem onSelect={() => dispatch({ type: "activateMany", ids: inactive })}>
          {t("mods.menu.activate")}
        </ContextMenuItem>
      )}
      {active.length > 0 && (
        <ContextMenuItem onSelect={() => dispatch({ type: "deactivateMany", ids: active })}>
          {t("mods.menu.deactivate")}
        </ContextMenuItem>
      )}
      {(deletable.length > 0 || subscribed.length > 0) && <ContextMenuSeparator />}
      {subscribed.length > 0 && (
        <ContextMenuItem
          className="text-destructive focus:text-destructive"
          onSelect={() => actions.onUnsubscribe(subscribed)}
        >
          {t("mods.menu.unsubscribe")}
        </ContextMenuItem>
      )}
      {deletable.length > 0 && (
        <ContextMenuItem
          className="text-destructive focus:text-destructive"
          onSelect={() => actions.onDelete(deletable)}
        >
          {t("mods.menu.delete")}
        </ContextMenuItem>
      )}
      <ModOptionsMenu mods={mods} {...actions.modOptions} />
    </>
  );
}
