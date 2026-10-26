import { useTranslation } from "react-i18next";

import type { SharedList } from "@/bindings";
import { FoldersMenu } from "@/components/toolbar/FoldersMenu";
import { LinkDialogs, useLinkActions } from "@/components/toolbar/ListLinkDialogs";
import {
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  MenubarTrigger,
} from "@/components/ui/menubar";

type FileMenuProps = {
  gameId: string;
  /** The list actions need a scanned game; folders and settings don't. */
  disabled: boolean;
  onImport: () => void;
  onAppend: () => void;
  onExport: () => void;
  onCopy: () => void;
  onHistory: () => void;
  onImportLink: (link: string) => Promise<boolean>;
  onShareRentry: () => Promise<SharedList | null>;
  onSettings: () => void;
};

/** Opening, saving and sharing mod lists, the game's folders and settings. */
export function FileMenu(props: FileMenuProps) {
  const { t } = useTranslation();
  const { disabled } = props;
  const links = useLinkActions(props);
  return (
    <>
      <MenubarMenu>
        <MenubarTrigger>{t("toolbar.menu.file")}</MenubarTrigger>
        <MenubarContent>
          <MenubarItem disabled={disabled} onSelect={props.onImport}>
            {t("toolbar.list.open")}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={props.onAppend}>
            {t("toolbar.list.append")}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={props.onExport}>
            {t("toolbar.list.export")}
          </MenubarItem>
          <MenubarSeparator />
          <MenubarItem disabled={disabled} onSelect={() => links.setImportOpen(true)}>
            {t("toolbar.list.importLink")}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={() => void links.share()}>
            {t("toolbar.list.share")}
          </MenubarItem>
          <MenubarItem disabled={disabled} onSelect={props.onCopy}>
            {t("toolbar.list.copy")}
          </MenubarItem>
          <MenubarSeparator />
          <MenubarItem disabled={disabled} onSelect={props.onHistory}>
            {t("toolbar.list.history")}
          </MenubarItem>
          <FoldersMenu gameId={props.gameId} />
          <MenubarSeparator />
          <MenubarItem onSelect={props.onSettings}>{t("toolbar.settings")}</MenubarItem>
        </MenubarContent>
      </MenubarMenu>
      <LinkDialogs actions={links} />
    </>
  );
}
