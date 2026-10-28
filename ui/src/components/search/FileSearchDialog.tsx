import { useTranslation } from "react-i18next";

import { FileSearchForm } from "@/components/search/FileSearchForm";
import { FileSearchResults } from "@/components/search/FileSearchResults";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { FileSearch } from "@/hooks/useFileSearch";
import type { ModsById } from "@/lib/types";

type FileSearchDialogProps = { search: FileSearch; mods: ModsById };

/** Searches text in the files of the mods (or the game's config folder). */
export function FileSearchDialog({ search, mods }: FileSearchDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={search.open} onOpenChange={search.setOpen}>
      <DialogContent className="sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{t("fileSearch.title")}</DialogTitle>
          <DialogDescription>{t("fileSearch.description")}</DialogDescription>
        </DialogHeader>
        <FileSearchForm search={search} />
        <FileSearchResults search={search} mods={mods} />
      </DialogContent>
    </Dialog>
  );
}
