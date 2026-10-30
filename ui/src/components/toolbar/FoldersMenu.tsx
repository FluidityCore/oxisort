import { useTranslation } from "react-i18next";

import {
  MenubarItem,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
} from "@/components/ui/menubar";
import { useFolders } from "@/hooks/useFolders";
import { folderLabel } from "@/lib/folderLabel";

/** The game's folders, listed afresh each time the submenu opens. */
export function FoldersMenu({ gameId }: { gameId: string }) {
  const { t } = useTranslation();
  const { folders, isLoading, refresh, openFolder } = useFolders(gameId);
  return (
    <MenubarSub
      onOpenChange={(open) => {
        if (open) void refresh();
      }}
    >
      <MenubarSubTrigger>{t("toolbar.folders.label")}</MenubarSubTrigger>
      <MenubarSubContent>
        {isLoading && <MenubarItem disabled>{t("toolbar.folders.loading")}</MenubarItem>}
        {!isLoading && folders.length === 0 && (
          <MenubarItem disabled>{t("toolbar.folders.none")}</MenubarItem>
        )}
        {folders.map((folder) => (
          <MenubarItem key={JSON.stringify(folder.id)} onSelect={() => void openFolder(folder.id)}>
            {folderLabel(folder.id)}
          </MenubarItem>
        ))}
      </MenubarSubContent>
    </MenubarSub>
  );
}
