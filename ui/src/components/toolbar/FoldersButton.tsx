import { FolderOpen } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useFolders } from "@/hooks/useFolders";

export function FoldersButton({ gameId }: { gameId: string }) {
  const { t } = useTranslation();
  const { folders, isLoading, refresh, openFolder } = useFolders(gameId);
  return (
    <DropdownMenu
      onOpenChange={(open) => {
        if (open) void refresh();
      }}
    >
      <DropdownMenuTrigger asChild>
        <Button variant="outline" size="sm">
          <FolderOpen /> {t("toolbar.folders.label")}
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {isLoading && <DropdownMenuItem disabled>{t("toolbar.folders.loading")}</DropdownMenuItem>}
        {!isLoading && folders.length === 0 && (
          <DropdownMenuItem disabled>{t("toolbar.folders.none")}</DropdownMenuItem>
        )}
        {folders.map((folder) => (
          <DropdownMenuItem
            key={JSON.stringify(folder.id)}
            onSelect={() => void openFolder(folder.id)}
          >
            {folder.label}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
