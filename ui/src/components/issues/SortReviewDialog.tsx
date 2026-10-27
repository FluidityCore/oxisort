import { useMemo, useState } from "react";
import { Download, ExternalLink, Search } from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useCatalogEntries, useOpenCatalogPage } from "@/hooks/useCatalog";
import type { SortReview } from "@/hooks/useSortReview";
import type { SteamCmdDownload } from "@/hooks/useSteamCmdDownload";
import type { CatalogEntries } from "@/lib/catalog";
import type { DependencyRow, DependencyStatus } from "@/lib/dependencyReview";
import { describeError } from "@/lib/messages";
import type { ModsById } from "@/lib/types";

type SortReviewDialogProps = {
  gameId: string;
  review: SortReview;
  mods: ModsById;
  steamcmd: SteamCmdDownload;
};

/** Before sorting: the dependencies of the active list, and which inactive ones to activate. */
export function SortReviewDialog({ gameId, review, mods, steamcmd }: SortReviewDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={review.rows !== null} onOpenChange={(open) => !open && review.close()}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("issues.sortReview.title")}</DialogTitle>
          <DialogDescription>{t("issues.sortReview.description")}</DialogDescription>
        </DialogHeader>
        {review.rows && (
          <ReviewContent
            gameId={gameId}
            rows={review.rows}
            mods={mods}
            steamcmd={steamcmd}
            review={review}
          />
        )}
      </DialogContent>
    </Dialog>
  );
}

type ReviewContentProps = {
  gameId: string;
  rows: DependencyRow[];
  mods: ModsById;
  steamcmd: SteamCmdDownload;
  review: SortReview;
};

/** The inactive dependencies to activate: all at first, as the user ticks them. */
function useSelection(rows: DependencyRow[]) {
  const [selected, setSelected] = useState(
    () => new Set(rows.filter(({ status }) => status === "inactive").map(({ id }) => id)),
  );
  const toggle = (id: string, checked: boolean) =>
    setSelected((current) => {
      const next = new Set(current);
      if (checked) next.add(id);
      else next.delete(id);
      return next;
    });
  const ids = rows.filter(({ id, status }) => status === "inactive" && selected.has(id));
  return { selected, toggle, ids: ids.map(({ id }) => id) };
}

/** Mounted only while the review is open, so each one starts with every inactive mod selected. */
function ReviewContent({ gameId, rows, mods, steamcmd, review }: ReviewContentProps) {
  const { t } = useTranslation();
  const [showSatisfied, setShowSatisfied] = useState(false);
  const { selected, toggle, ids } = useSelection(rows);
  const missingIds = useMemo(
    () => rows.filter(({ status }) => status === "missing").map(({ id }) => id),
    [rows],
  );
  const catalog = useCatalogEntries(gameId, missingIds);

  return (
    <>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox
          checked={showSatisfied}
          onCheckedChange={(next) => setShowSatisfied(next === true)}
        />
        {t("issues.sortReview.showSatisfied")}
      </label>
      <div className="flex max-h-[50vh] flex-col gap-4 overflow-y-auto">
        {(["inactive", "missing", "satisfied"] as const).map((status) => (
          <Group
            key={status}
            status={status}
            rows={rows.filter((row) => row.status === status)}
            hidden={status === "satisfied" && !showSatisfied}
            renderRow={(row) => (
              <ReviewRow
                key={row.id}
                gameId={gameId}
                row={row}
                name={mods[row.id]?.name ?? catalog[row.id]?.name}
                catalog={catalog}
                checked={selected.has(row.id)}
                onCheckedChange={(checked) => toggle(row.id, checked)}
                steamcmd={steamcmd}
                onDownloadStarted={review.close}
              />
            )}
          />
        ))}
      </div>
      <DialogFooter>
        <Button variant="outline" onClick={() => void review.sortWith([])}>
          {t("issues.sortReview.sortWithout")}
        </Button>
        <Button disabled={ids.length === 0} onClick={() => void review.sortWith(ids)}>
          {t("issues.sortReview.addAndSort")}
        </Button>
      </DialogFooter>
    </>
  );
}

type GroupProps = {
  status: DependencyStatus;
  rows: DependencyRow[];
  hidden: boolean;
  renderRow: (row: DependencyRow) => React.ReactNode;
};

function Group({ status, rows, hidden, renderRow }: GroupProps) {
  const { t } = useTranslation();
  if (hidden || rows.length === 0) return null;
  return (
    <section>
      <h3 className="mb-1 text-xs font-medium text-muted-foreground">
        {t(`issues.sortReview.group.${status}`)} ({rows.length})
      </h3>
      <ul className="divide-y rounded-lg border">{rows.map(renderRow)}</ul>
    </section>
  );
}

type ReviewRowProps = {
  gameId: string;
  row: DependencyRow;
  /** The installed mod's name or the catalog's, when either knows it. */
  name: string | undefined;
  catalog: CatalogEntries;
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  steamcmd: SteamCmdDownload;
  onDownloadStarted: () => void;
};

function ReviewRow(props: ReviewRowProps) {
  const { t } = useTranslation();
  const { row, name, checked, onCheckedChange } = props;
  return (
    <li className="flex items-center gap-2 px-3 py-2" data-testid="dependency-row">
      {row.status === "inactive" && (
        <Checkbox
          checked={checked}
          onCheckedChange={(next) => onCheckedChange(next === true)}
          aria-label={t("issues.sortReview.activate", { name: name ?? row.id })}
        />
      )}
      <div className="min-w-0 flex-1">
        <div className="font-medium break-all">{name ?? row.id}</div>
        {name && <div className="font-mono text-xs break-all text-muted-foreground">{row.id}</div>}
        <div className="text-xs text-muted-foreground">
          {t("issues.sortReview.requiredBy", { mods: row.requiredBy.join(", ") })}
        </div>
      </div>
      {row.status === "missing" && <MissingActions {...props} />}
    </li>
  );
}

/** Where to get a mod that isn't installed: its Workshop page, or a search, and SteamCMD. */
function MissingActions({ gameId, row, catalog, steamcmd, onDownloadStarted }: ReviewRowProps) {
  const { t } = useTranslation();
  const openWorkshop = useOpenCatalogPage(gameId);
  const entry = catalog[row.id];
  const search = async () => {
    const result = await commands.openModSearch(gameId, row.id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const download = async () => {
    if (entry && (await steamcmd.start([{ id: entry.remote_id, name: entry.name }]))) {
      onDownloadStarted();
    }
  };
  return (
    <>
      {entry ? (
        <Button variant="outline" size="xs" onClick={() => void openWorkshop(row.id)}>
          <ExternalLink /> {t("issues.sortReview.workshop")}
        </Button>
      ) : (
        <Button variant="outline" size="xs" onClick={() => void search()}>
          <Search /> {t("issues.sortReview.search")}
        </Button>
      )}
      {entry && steamcmd.supported && (
        <Button variant="outline" size="xs" onClick={() => void download()}>
          <Download /> {t("issues.sortReview.download")}
        </Button>
      )}
    </>
  );
}
