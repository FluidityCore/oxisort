import { useTranslation } from "react-i18next";

import { FileSearchForm } from "@/components/search/FileSearchForm";
import { FileSearchResults } from "@/components/search/FileSearchResults";
import type { FileSearch } from "@/hooks/useFileSearch";
import type { ModsById } from "@/lib/types";

type FileSearchViewProps = { search: FileSearch; mods: ModsById };

/** The Files tab: searches text in the files of the mods (or the game's config folder). */
export function FileSearchView({ search, mods }: FileSearchViewProps) {
  const { t } = useTranslation();
  return (
    <main
      className="flex min-h-0 flex-1 flex-col gap-4 px-6 py-5"
      aria-labelledby="file-search-title"
      data-testid="file-search-view"
    >
      <header className="flex flex-col gap-1">
        <h2 id="file-search-title" className="text-xl font-semibold">
          {t("fileSearch.title")}
        </h2>
        <p className="max-w-[65ch] text-sm text-muted-foreground">{t("fileSearch.description")}</p>
      </header>
      <FileSearchForm search={search} />
      <FileSearchResults search={search} mods={mods} />
    </main>
  );
}
