import type { Dispatch } from "react";
import { Copy, Download, ExternalLink, Search, Trash2 } from "lucide-react";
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
import type { ModListAction } from "@/state/modListReducer";

type MissingModsDialogProps = {
  gameId: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Active ids that aren't installed. */
  missing: string[];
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
  dependencies,
  catalog,
  onOpenWorkshop,
  onDownload,
  dispatch,
}: MissingModsDialogProps) {
  const search = async (id: string) => {
    const result = await commands.openModSearch(gameId, id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const copy = async (id: string) => {
    try {
      await navigator.clipboard.writeText(id);
      toast.success(`Copied ${id}`);
    } catch {
      toast.error("Couldn't copy to the clipboard");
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
          <DialogTitle>Missing mods</DialogTitle>
          <DialogDescription>
            Mods in your active list, or required by it, that aren't installed.
          </DialogDescription>
        </DialogHeader>
        <div className="flex max-h-[60vh] flex-col gap-4 overflow-y-auto">
          {missing.length === 0 && dependencies.length === 0 && (
            <p className="py-6 text-center text-muted-foreground">Nothing is missing.</p>
          )}
          <Section title="Not installed" count={missing.length}>
            {missing.map((id) => (
              <Row
                key={id}
                id={id}
                name={catalog[id]?.name}
                origin="In the active list"
                {...actions}
                onRemove={() => dispatch({ type: "removeMissing", id })}
              />
            ))}
          </Section>
          <Section title="Missing dependencies" count={dependencies.length}>
            {dependencies.map(({ id, requiredBy }) => (
              <Row
                key={id}
                id={id}
                name={catalog[id]?.name}
                origin={`Required by ${requiredBy.join(", ")}`}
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
  if (!onDownload || downloads.length === 0) return null;
  return (
    <DialogFooter>
      <Button onClick={() => onDownload(downloads)}>
        <Download /> Download with SteamCMD ({downloads.length})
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
  onRemove?: () => void;
};

function Row({ id, name, origin, onCopy, onSearch, onWorkshop, onRemove }: RowProps) {
  return (
    <li className="flex items-center gap-2 px-3 py-2">
      <div className="min-w-0 flex-1">
        <div className="font-medium break-all">{name ?? id}</div>
        {name && <div className="font-mono text-xs break-all text-muted-foreground">{id}</div>}
        <div className="text-xs text-muted-foreground">{origin}</div>
      </div>
      {name && (
        <Button
          variant="outline"
          size="xs"
          aria-label={`Open ${name} on the Workshop`}
          onClick={() => onWorkshop(id)}
        >
          <ExternalLink /> Workshop
        </Button>
      )}
      <Button variant="outline" size="xs" aria-label={`Copy id ${id}`} onClick={() => onCopy(id)}>
        <Copy /> Copy id
      </Button>
      <Button
        variant="outline"
        size="xs"
        aria-label={`Search for ${id}`}
        onClick={() => onSearch(id)}
      >
        <Search /> Search
      </Button>
      {onRemove && (
        <Button variant="outline" size="xs" aria-label={`Remove ${id}`} onClick={onRemove}>
          <Trash2 /> Remove
        </Button>
      )}
    </li>
  );
}
