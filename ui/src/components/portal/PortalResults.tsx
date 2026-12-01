import { ChevronLeft, ChevronRight, Download, LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { PortalSearchHit_Serialize } from "@/bindings";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { PortalSearch } from "@/hooks/usePortalSearch";
import { formatDownloads, hitBadge, pageCount } from "@/lib/portal";
import { cn } from "@/lib/utils";

type ResultsProps = {
  search: PortalSearch;
  selected: string | null;
  onSelect: (name: string) => void;
};

/** The search results of the portal, a page at a time, and the controls to change page. */
export function PortalResults({ search, selected, onSelect }: ResultsProps) {
  const { outcome, loading } = search;
  if (!outcome) return <LoadingCatalog />;
  if (!outcome.ok) return <SearchError message={outcome.message} onRetry={search.refresh} />;
  const { hits, total, page } = outcome.data;
  return (
    <div className="flex min-h-0 flex-col gap-2" aria-busy={loading}>
      {hits.length === 0 ? (
        <EmptyResults />
      ) : (
        <ul
          className={cn(
            "flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto",
            loading && "opacity-60",
          )}
          data-testid="portal-results"
        >
          {hits.map((hit) => (
            <ResultRow
              key={hit.item.name}
              hit={hit}
              selected={hit.item.name === selected}
              onSelect={() => onSelect(hit.item.name)}
            />
          ))}
        </ul>
      )}
      <Pager page={page} total={total} loading={loading} onPage={search.setPage} />
    </div>
  );
}

function LoadingCatalog() {
  const { t } = useTranslation();
  return (
    <div
      role="status"
      className="flex flex-col items-center justify-center gap-2 p-6 text-center text-sm text-muted-foreground"
    >
      <LoaderCircle className="animate-spin" aria-hidden="true" />
      <p>{t("portal.loading")}</p>
      <p className="text-xs">{t("portal.loadingHint")}</p>
    </div>
  );
}

function SearchError({ message, onRetry }: { message: string; onRetry: () => void }) {
  const { t } = useTranslation();
  return (
    <div role="alert" className="flex flex-col items-start gap-2 p-3 text-sm">
      <p className="text-destructive">{t("portal.searchFailed", { detail: message })}</p>
      <Button variant="outline" size="sm" onClick={onRetry}>
        {t("portal.retry")}
      </Button>
    </div>
  );
}

function EmptyResults() {
  const { t } = useTranslation();
  return <p className="flex-1 p-3 text-sm text-muted-foreground">{t("portal.noResults")}</p>;
}

type RowProps = { hit: PortalSearchHit_Serialize; selected: boolean; onSelect: () => void };

function ResultRow({ hit, selected, onSelect }: RowProps) {
  const { item } = hit;
  return (
    <li>
      <button
        type="button"
        aria-pressed={selected}
        onClick={onSelect}
        className={cn(
          "flex w-full gap-3 rounded-lg border p-2 text-left outline-none transition-colors",
          "hover:bg-muted focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50",
          selected && "border-primary bg-muted",
        )}
      >
        <Thumbnail url={hit.thumbnail_url} />
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="flex flex-wrap items-center gap-x-2 gap-y-0.5">
            <span className="truncate text-sm font-medium">{item.title || item.name}</span>
            <HitBadge hit={hit} />
          </span>
          <span className="text-xs text-muted-foreground">
            {item.owner} · <Download className="inline size-3" aria-hidden="true" />{" "}
            {formatDownloads(item.downloads_count)}
          </span>
          <span className="line-clamp-2 text-xs text-muted-foreground">{item.summary}</span>
        </span>
      </button>
    </li>
  );
}

/** The portal's list carries no thumbnails, so without one there is no box. */
function Thumbnail({ url }: { url: string | null }) {
  if (!url) return null;
  return (
    <span className="size-12 shrink-0 overflow-hidden rounded-md bg-muted">
      <img src={url} alt="" loading="lazy" className="size-full object-cover" />
    </span>
  );
}

function HitBadge({ hit }: { hit: PortalSearchHit_Serialize }) {
  const { t } = useTranslation();
  const badge = hitBadge(hit);
  if (badge === "update") {
    return (
      <Badge variant="outline" className="border-warning/60 text-warning">
        {t("portal.badge.update")}
      </Badge>
    );
  }
  if (badge === "installed") {
    return (
      <Badge variant="secondary">
        {t("portal.badge.installed", { version: hit.installed_version })}
      </Badge>
    );
  }
  return null;
}

type PagerProps = { page: number; total: number; loading: boolean; onPage: (page: number) => void };

function Pager({ page, total, loading, onPage }: PagerProps) {
  const { t } = useTranslation();
  const pages = pageCount(total);
  return (
    <div className="flex items-center justify-between gap-2 text-xs text-muted-foreground">
      <span>{t("portal.page", { page, pages, total })}</span>
      <span className="flex gap-1">
        <Button
          variant="outline"
          size="icon-sm"
          aria-label={t("portal.previousPage")}
          disabled={loading || page <= 1}
          onClick={() => onPage(page - 1)}
        >
          <ChevronLeft />
        </Button>
        <Button
          variant="outline"
          size="icon-sm"
          aria-label={t("portal.nextPage")}
          disabled={loading || page >= pages}
          onClick={() => onPage(page + 1)}
        >
          <ChevronRight />
        </Button>
      </span>
    </div>
  );
}
