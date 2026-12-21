import type { Dispatch } from "react";
import { ArrowRightLeft, Copy, Download, ExternalLink, Search, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { WorkshopDownload } from "@/hooks/useSteamCmdDownload";
import type { CatalogEntries } from "@/lib/catalog";
import { describeError } from "@/lib/messages";
import type { MissingDependency } from "@/lib/missing";
import type { ModsById, RenamedMod } from "@/lib/types";
import type { ModListAction } from "@/state/modListReducer";

type MissingModsDialogProps = {
  gameId: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Active ids that aren't installed. */
  missing: string[];
  /** Missing ids whose Workshop item now ships them under another id. */
  renamed: RenamedMod[];
  mods: ModsById;
  dependencies: MissingDependency[];
  /** Names and Workshop ids of the missing mods the catalog knows. */
  catalog: CatalogEntries;
  /** Opens the Workshop page of the catalog mod with this id. */
  onOpenWorkshop: (id: string) => void;
  /** Downloads mods with SteamCMD; absent when the game can't use it. */
  onDownload?: (items: WorkshopDownload[]) => Promise<boolean>;
  dispatch: Dispatch<ModListAction>;
};

/** Mods the active list needs that aren't installed, and what to do about them. */
export function MissingModsDialog({
  gameId,
  open,
  onOpenChange,
  missing,
  renamed,
  mods,
  dependencies,
  catalog,
  onOpenWorkshop,
  onDownload,
  dispatch,
}: MissingModsDialogProps) {
  const { t } = useTranslation();
  const search = async (id: string) => {
    const result = await commands.openModSearch(gameId, id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const copy = async (id: string) => {
    try {
      await navigator.clipboard.writeText(id);
      toast.success(t("issues.missingDialog.copied", { id }));
    } catch {
      toast.error(t("issues.missingDialog.copyFailed"));
    }
  };
  const actions = {
    onCopy: (id: string) => void copy(id),
    onSearch: (id: string) => void search(id),
    onWorkshop: onOpenWorkshop,
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("issues.missingDialog.title")}</DialogTitle>
          <DialogDescription>{t("issues.missingDialog.description")}</DialogDescription>
        </DialogHeader>
        <div className="flex max-h-[60vh] flex-col gap-4 overflow-y-auto">
          {missing.length === 0 && dependencies.length === 0 && (
            <p className="py-6 text-center text-muted-foreground">
              {t("issues.missingDialog.nothing")}
            </p>
          )}
          <Section title={t("issues.missingDialog.notInstalled")} count={missing.length}>
            {missing.map((id) => {
              const to = renamed.find(({ from }) => from === id)?.to;
              return (
                <Row
                  key={id}
                  id={id}
                  name={catalog[id]?.name}
                  origin={
                    to
                      ? t("issues.missingDialog.renamed", { name: mods[to]?.name ?? to, id: to })
                      : t("issues.missingDialog.inActiveList")
                  }
                  {...actions}
                  onReplace={
                    to ? () => dispatch({ type: "replaceMissing", from: id, to }) : undefined
                  }
                  onRemove={() => dispatch({ type: "removeMissing", id })}
                />
              );
            })}
          </Section>
          <Section title={t("issues.missingDialog.dependencies")} count={dependencies.length}>
            {dependencies.map(({ id, requiredBy }) => (
              <Row
                key={id}
                id={id}
                name={catalog[id]?.name}
                origin={t("issues.missingDialog.requiredBy", { mods: requiredBy.join(", ") })}
                {...actions}
              />
            ))}
          </Section>
        </div>
        <DownloadAll
          downloads={downloadable(catalog, [...missing, ...dependencies.map(({ id }) => id)])}
          onDownload={
            onDownload &&
            ((items) => void onDownload(items).then((started) => started && onOpenChange(false)))
          }
        />
      </DialogContent>
    </Dialog>
  );
}

/** The mods among `ids` the catalog knows a Workshop id for: the ones SteamCMD can download. */
function downloadable(catalog: CatalogEntries, ids: string[]): WorkshopDownload[] {
  return ids.flatMap((id) => {
    const entry = catalog[id];
    return entry ? [{ id: entry.remote_id, name: entry.name }] : [];
  });
}

type DownloadAllProps = {
  downloads: WorkshopDownload[];
  onDownload: ((items: WorkshopDownload[]) => void) | undefined;
};

function DownloadAll({ downloads, onDownload }: DownloadAllProps) {
  const { t } = useTranslation();
  if (!onDownload || downloads.length === 0) return null;
  return (
    <DialogFooter>
      <Button onClick={() => onDownload(downloads)}>
        <Download /> {t("issues.missingDialog.download", { count: downloads.length })}
      </Button>
    </DialogFooter>
  );
}

type SectionProps = { title: string; count: number; children: React.ReactNode };

function Section({ title, count, children }: SectionProps) {
  if (count === 0) return null;
  return (
    <section>
      <h3 className="mb-1 text-xs font-medium text-muted-foreground">
        {title} ({count})
      </h3>
      <ul className="divide-y rounded-lg border">{children}</ul>
    </section>
  );
}

type RowProps = {
  id: string;
  /** The catalog's name for the mod, when it knows it. */
  name: string | undefined;
  origin: string;
  onCopy: (id: string) => void;
  onSearch: (id: string) => void;
  onWorkshop: (id: string) => void;
  /** Puts the mod the same Workshop item ships now in this one's place. */
  onReplace?: () => void;
  onRemove?: () => void;
};

function Row({ id, name, origin, onCopy, onSearch, onWorkshop, onReplace, onRemove }: RowProps) {
  const { t } = useTranslation();
  return (
    <li className="flex items-center gap-2 px-3 py-2">
      <div className="min-w-0 flex-1">
        <div className="font-medium break-all">{name ?? id}</div>
        {name && <div className="font-mono text-xs break-all text-muted-foreground">{id}</div>}
        <div className="text-xs text-muted-foreground">{origin}</div>
      </div>
      {onReplace && (
        <Button
          size="xs"
          aria-label={t("issues.missingDialog.replaceLabel", { id })}
          onClick={onReplace}
        >
          <ArrowRightLeft /> {t("issues.missingDialog.replace")}
        </Button>
      )}
      {name && (
        <Button
          variant="outline"
          size="xs"
          aria-label={t("issues.missingDialog.workshopLabel", { name })}
          onClick={() => onWorkshop(id)}
        >
          <ExternalLink /> {t("issues.missingDialog.workshop")}
        </Button>
      )}
      <Button
        variant="outline"
        size="xs"
        aria-label={t("issues.missingDialog.copyIdLabel", { id })}
        onClick={() => onCopy(id)}
      >
        <Copy /> {t("issues.missingDialog.copyId")}
      </Button>
      <Button
        variant="outline"
        size="xs"
        aria-label={t("issues.missingDialog.searchLabel", { id })}
        onClick={() => onSearch(id)}
      >
        <Search /> {t("issues.missingDialog.search")}
      </Button>
      {onRemove && (
        <Button
          variant="outline"
          size="xs"
          aria-label={t("issues.missingDialog.removeLabel", { id })}
          onClick={onRemove}
        >
          <Trash2 /> {t("issues.missingDialog.remove")}
        </Button>
      )}
    </li>
  );
}
