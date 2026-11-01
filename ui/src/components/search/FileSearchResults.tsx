import { Copy, ExternalLink, FolderOpen, LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Virtuoso } from "react-virtuoso";

import { Button } from "@/components/ui/button";
import type { FileSearch, SearchHit } from "@/hooks/useFileSearch";
import type { ModsById } from "@/lib/types";

type FileSearchResultsProps = { search: FileSearch; mods: ModsById };

/** What the search found so far, virtualized, and how it ended. */
export function FileSearchResults({ search, mods }: FileSearchResultsProps) {
  const { hits } = search;
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-2">
      <SearchStatus search={search} />
      <div className="min-h-40 flex-1 rounded-md border" data-testid="search-results">
        <Virtuoso
          data={hits}
          computeItemKey={(index, hit) => `${index}:${hit.mod_id}:${hit.file}:${hit.line}`}
          itemContent={(_, hit) => <HitRow hit={hit} mods={mods} search={search} />}
        />
      </div>
    </div>
  );
}

function SearchStatus({ search }: { search: FileSearch }) {
  const { t } = useTranslation();
  const { summary, searching, hits } = search;
  if (searching) {
    return (
      <p className="flex items-center gap-2 text-xs text-muted-foreground" role="status">
        <LoaderCircle className="size-3.5 animate-spin" />
        {t("fileSearch.searching", { count: hits.length })}
      </p>
    );
  }
  if (!summary) return null;
  const key = summary.cancelled ? "cancelled" : summary.truncated ? "truncated" : "done";
  return (
    <p className="text-xs text-muted-foreground" role="status">
      {t(`fileSearch.${key}`, { count: summary.hits, files: summary.files })}
    </p>
  );
}

type HitRowProps = { hit: SearchHit; mods: ModsById; search: FileSearch };

function HitRow({ hit, mods, search }: HitRowProps) {
  const { t } = useTranslation();
  const owner = hit.mod_id ? (mods[hit.mod_id]?.name ?? hit.mod_id) : t("fileSearch.configFolder");
  return (
    <div
      className="flex items-start gap-2 border-b px-2 py-1.5"
      data-testid="search-hit"
      data-file={hit.file}
      data-line={hit.line}
    >
      <div className="min-w-0 flex-1">
        <p className="truncate text-xs">
          <span className="font-medium">{owner}</span>
          <span className="text-muted-foreground">
            {" · "}
            {hit.file}:{hit.line}
          </span>
        </p>
        <p className="truncate font-mono text-xs text-muted-foreground">{hit.preview}</p>
      </div>
      <RowActions hit={hit} search={search} />
    </div>
  );
}

function RowActions({ hit, search }: { hit: SearchHit; search: FileSearch }) {
  const { t } = useTranslation();
  return (
    <div className="flex shrink-0 gap-0.5">
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("fileSearch.openFile")}
        title={t("fileSearch.openFile")}
        onClick={() => search.openFile(hit)}
      >
        <ExternalLink />
      </Button>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("fileSearch.openFolder")}
        title={t("fileSearch.openFolder")}
        onClick={() => search.revealFile(hit)}
      >
        <FolderOpen />
      </Button>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("fileSearch.copyPath")}
        title={t("fileSearch.copyPath")}
        onClick={() => search.copyPath(hit)}
      >
        <Copy />
      </Button>
    </div>
  );
}
