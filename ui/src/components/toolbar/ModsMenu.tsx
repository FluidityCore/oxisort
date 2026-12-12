import { LoaderCircle } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { FileConflictsDialog } from "@/components/mods/FileConflictsDialog";
import { ListTestDialog, type ListTestFolder } from "@/components/mods/ListTestDialog";
import { ReplacementsDialog } from "@/components/replacements/ReplacementsDialog";
import {
  ClearRestoreDialogs,
  ClearRestoreItems,
  type Asking,
  type ClearRestoreProps,
} from "@/components/toolbar/ClearRestoreItems";
import { AddModDialog, AddModMenu, useAddMod } from "@/components/toolbar/AddModMenu";
import {
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  MenubarTrigger,
} from "@/components/ui/menubar";
import type { Mod } from "@/lib/types";
import type { GithubMods } from "@/hooks/useGithubMods";
import type { PortalTab } from "@/hooks/usePortalDialog";
import type { IntegrityPanel } from "@/hooks/useIntegrity";
import type { Replacements } from "@/hooks/useReplacements";

type ModsMenuProps = {
  gameId: string;
  /** The active list, in load order. */
  active: string[];
  /** Whether the game's mods can conflict over files, so the list of conflicts applies. */
  fileConflicts: boolean;
  /** Where the game tests the list by starting itself (see `test_mod_list`); null if it can't. */
  listTest: ListTestFolder | null;
  /** Installed mods, to name the ones a list test blames and say what clearing keeps. */
  mods: Mod[];
  disabled: boolean;
  onModInstalled: () => void;
  replacements: Replacements;
  github: GithubMods;
  /** Whether the game has an official mod portal to search and install from. */
  modPortal: boolean;
  onModPortal: (tab: PortalTab) => void;
  checkingUpdates: boolean;
  onCheckUpdates: () => void;
  updatingAll: boolean;
  onUpdateAll: () => void;
  onActivateDependencies: () => void;
  integrity: { duplicates: number; unreadable: number; onOpen: (panel: IntegrityPanel) => void };
  clearRestore: ClearRestoreProps;
};

/** Adding mods and keeping the installed ones in order. */
export function ModsMenu(props: ModsMenuProps) {
  const { t } = useTranslation();
  const { disabled, replacements } = props;
  const [replacementsOpen, setReplacementsOpen] = useState(false);
  const [conflictsOpen, setConflictsOpen] = useState(false);
  const [testOpen, setTestOpen] = useState(false);
  const [asking, setAsking] = useState<Asking>(null);
  const add = useAddMod(props.gameId, props.onModInstalled);
  const count = replacements.list.length;
  return (
    <>
      <MenubarMenu>
        <MenubarTrigger>{t("toolbar.menu.mods")}</MenubarTrigger>
        <MenubarContent>
          <AddModMenu
            add={add}
            disabled={disabled}
            onGithub={(repo) => props.github.setTarget({ kind: "install", repo })}
          />
          {props.modPortal && (
            <>
              <MenubarItem disabled={disabled} onSelect={() => props.onModPortal("search")}>
                {t("portal.menu")}
              </MenubarItem>
              <MenubarItem disabled={disabled} onSelect={() => props.onModPortal("updates")}>
                {t("portal.menuUpdates")}
              </MenubarItem>
            </>
          )}
          <MenubarSeparator />
          <MenubarItem disabled={disabled} onSelect={() => setReplacementsOpen(true)}>
            {t("toolbar.replacements")}
            {count > 0 ? ` (${count})` : ""}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={() => props.github.setPanelOpen(true)}>
            {t("github.menu.panel")}
          </MenubarItem>
          <MenubarItem disabled={disabled || props.checkingUpdates} onSelect={props.onCheckUpdates}>
            {props.checkingUpdates && <LoaderCircle className="animate-spin" />}
            {t("toolbar.checkUpdates")}
          </MenubarItem>
          <MenubarItem disabled={disabled || props.updatingAll} onSelect={props.onUpdateAll}>
            {props.updatingAll && <LoaderCircle className="animate-spin" />}
            {t("toolbar.updateAll")}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={props.onActivateDependencies}>
            {t("issues.panel.activateDependencies")}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={() => props.integrity.onOpen("duplicates")}>
            {t("integrity.menu.duplicates")}
            {props.integrity.duplicates > 0 ? ` (${props.integrity.duplicates})` : ""}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={() => props.integrity.onOpen("unreadable")}>
            {t("integrity.menu.unreadable")}
            {props.integrity.unreadable > 0 ? ` (${props.integrity.unreadable})` : ""}
          </MenubarItem>
          {props.fileConflicts && (
            <MenubarItem disabled={disabled} onSelect={() => setConflictsOpen(true)}>
              {t("integrity.conflicts.menu")}
            </MenubarItem>
          )}
          {props.listTest && (
            <MenubarItem disabled={disabled} onSelect={() => setTestOpen(true)}>
              {t("integrity.listTest.menu")}
            </MenubarItem>
          )}
          <MenubarSeparator />
          <ClearRestoreItems
            disabled={disabled}
            canRestore={props.clearRestore.canRestore}
            onAsk={setAsking}
          />
        </MenubarContent>
      </MenubarMenu>
      <AddModDialog
        add={add}
        onGithub={(repo) => props.github.setTarget({ kind: "install", repo })}
      />
      <ClearRestoreDialogs
        {...props.clearRestore}
        asking={asking}
        mods={props.mods}
        onClose={() => setAsking(null)}
      />
      {conflictsOpen && (
        <FileConflictsDialog
          gameId={props.gameId}
          active={props.active}
          open
          onOpenChange={setConflictsOpen}
        />
      )}
      {testOpen && props.listTest && (
        <ListTestDialog
          gameId={props.gameId}
          folder={props.listTest}
          active={props.active}
          mods={props.mods}
          open
          onOpenChange={setTestOpen}
        />
      )}
      <ReplacementsDialog
        open={replacementsOpen}
        onOpenChange={setReplacementsOpen}
        replacements={replacements}
      />
    </>
  );
}
