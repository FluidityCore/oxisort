import type { ComponentProps } from "react";
import { useTranslation } from "react-i18next";

import type { SharedList } from "@/bindings";
import { NotesImportDialog } from "@/components/mods/NotesImportDialog";
import { ModExchangeItems } from "@/components/toolbar/ModExchangeItems";
import { useModExchange, type ModExchangeProps } from "@/hooks/useModExchange";
import { FoldersMenu } from "@/components/toolbar/FoldersMenu";
import {
  LinkDialogs,
  useLinkActions,
  type LinkActions,
} from "@/components/toolbar/ListLinkDialogs";
import {
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  MenubarShortcut,
  MenubarTrigger,
} from "@/components/ui/menubar";
import { SHORTCUTS, ariaShortcut, type ShortcutId } from "@/lib/shortcuts";

type ShortcutItemProps = ComponentProps<typeof MenubarItem> & { shortcut: ShortcutId };

/** A menu item that shows its shortcut at the right edge. */
function ShortcutItem({ shortcut, children, ...props }: ShortcutItemProps) {
  return (
    <MenubarItem aria-keyshortcuts={ariaShortcut(shortcut)} {...props}>
      {children}
      <MenubarShortcut>{SHORTCUTS[shortcut].label}</MenubarShortcut>
    </MenubarItem>
  );
}

type FileMenuProps = ModExchangeProps & {
  /** The list actions need a scanned game; folders and settings don't. */
  disabled: boolean;
  onImport: () => void;
  onImportSave: () => void;
  onAppend: () => void;
  onExport: () => void;
  /** Saves the list into a saved game or server; absent when the game keeps no such lists. */
  onSaveInto?: () => void;
  onCopy: () => void;
  onHistory: () => void;
  onImportLink: (link: string) => Promise<boolean>;
  onShareRentry: () => Promise<SharedList | null>;
  onShareAnnotated: (
    includeComments: boolean,
    includePatches: boolean,
  ) => Promise<SharedList | null>;
  onSettings: () => void;
};

/** Opening, saving and sharing mod lists, the game's folders and settings. */
export function FileMenu(props: FileMenuProps) {
  const { t } = useTranslation();
  const { disabled } = props;
  const links = useLinkActions(props);
  const exchange = useModExchange(props);
  return (
    <>
      <MenubarMenu>
        <MenubarTrigger>{t("toolbar.menu.file")}</MenubarTrigger>
        <MenubarContent>
          <ListFileItems {...props} />
          <MenubarSeparator />
          <ListLinkItems props={props} links={links} />
          <MenubarSeparator />
          <MenubarItem disabled={disabled} onSelect={props.onHistory}>
            {t("toolbar.list.history")}
          </MenubarItem>
          <ModExchangeItems exchange={exchange} disabled={disabled} />
          <FoldersMenu gameId={props.gameId} />
          <MenubarSeparator />
          <ShortcutItem shortcut="settings" onSelect={props.onSettings}>
            {t("toolbar.settings")}
          </ShortcutItem>
        </MenubarContent>
      </MenubarMenu>
      <LinkDialogs actions={links} />
      <NotesImportDialog exchange={exchange} />
    </>
  );
}

function ListFileItems(props: FileMenuProps) {
  const { t } = useTranslation();
  const { disabled } = props;
  return (
    <>
      <ShortcutItem shortcut="open" disabled={disabled} onSelect={props.onImport}>
        {t("toolbar.list.open")}
      </ShortcutItem>
      <MenubarItem disabled={disabled} onSelect={props.onImportSave}>
        {t("lastSave.menu.import")}
      </MenubarItem>
      <ShortcutItem shortcut="append" disabled={disabled} onSelect={props.onAppend}>
        {t("toolbar.list.append")}
      </ShortcutItem>
      <ShortcutItem shortcut="export" disabled={disabled} onSelect={props.onExport}>
        {t("toolbar.list.export")}
      </ShortcutItem>
      {props.onSaveInto && (
        <MenubarItem disabled={disabled} onSelect={props.onSaveInto}>
          {t("toolbar.list.saveInto")}
        </MenubarItem>
      )}
    </>
  );
}

function ListLinkItems({ props, links }: { props: FileMenuProps; links: LinkActions }) {
  const { t } = useTranslation();
  const { disabled } = props;
  return (
    <>
      <MenubarItem disabled={disabled} onSelect={() => links.setImportOpen(true)}>
        {t("toolbar.list.importLink")}
      </MenubarItem>
      <MenubarItem disabled={disabled} onSelect={() => void links.share()}>
        {t("toolbar.list.share")}
      </MenubarItem>
      <MenubarItem disabled={disabled || links.busy} onSelect={() => links.prepareShare()}>
        {t("toolbar.list.shareTagged")}
      </MenubarItem>
      <MenubarItem disabled={disabled} onSelect={props.onCopy}>
        {t("toolbar.list.copy")}
      </MenubarItem>
    </>
  );
}
