import { useTranslation } from "react-i18next";
import { Virtuoso } from "react-virtuoso";
import type { NoteChange_Serialize as NoteChange } from "@/bindings";
import type { ModNote } from "@/lib/types";
import { MOD_COLORS } from "@/lib/modColors";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { ModExchange } from "@/hooks/useModExchange";

export function NotesImportDialog({ exchange }: { exchange: ModExchange }) {
  const { t } = useTranslation();
  const preview = exchange.pending?.preview;
  const unknown = preview?.unknown_ids ?? [];
  const changes = preview?.changes ?? [];
  return (
    <Dialog
      open={exchange.pending !== null}
      onOpenChange={(open) => !open && !exchange.busy && exchange.close()}
    >
      <DialogContent className="sm:max-w-2xl" data-testid="notes-import-preview">
        <DialogHeader>
          <DialogTitle>{t("toolbar.exchange.import")}</DialogTitle>
          <DialogDescription>{t("toolbar.exchange.help")}</DialogDescription>
        </DialogHeader>
        <PreviewChanges changes={changes} unknown={unknown} />
        <DialogFooter>
          <Button variant="outline" disabled={exchange.busy} onClick={exchange.close}>
            {t("common.cancel")}
          </Button>
          <Button
            disabled={exchange.busy || unknown.length > 0 || changes.length === 0}
            onClick={() => void exchange.apply()}
          >
            {t("toolbar.exchange.apply")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function PreviewChanges({ changes, unknown }: { changes: NoteChange[]; unknown: string[] }) {
  const { t } = useTranslation();
  return (
    <>
      <p className="text-sm">{t("toolbar.exchange.affected", { count: changes.length })}</p>
      {unknown.length > 0 && (
        <p role="alert" className="break-all text-sm text-destructive">
          {t("toolbar.exchange.unknown", { ids: unknown.join(", ") })}
        </p>
      )}
      {changes.length > 0 && (
        <Virtuoso
          style={{ height: 320 }}
          data={changes}
          itemContent={(_, change) => <NoteChangeRow change={change} />}
        />
      )}
    </>
  );
}

function NoteChangeRow({ change }: { change: NoteChange }) {
  const { t } = useTranslation();
  return (
    <article className="mb-2 space-y-2 rounded-md border p-3 text-sm">
      <p className="font-medium">
        {change.name} <span className="break-all text-xs text-muted-foreground">{change.id}</span>
      </p>
      {change.added_tags.length > 0 && (
        <p>{t("toolbar.exchange.added", { tags: change.added_tags.join(", ") })}</p>
      )}
      {change.removed_tags.length > 0 && (
        <p>{t("toolbar.exchange.removed", { tags: change.removed_tags.join(", ") })}</p>
      )}
      <div className="grid grid-cols-2 gap-3">
        <NoteValue label={t("toolbar.exchange.before")} note={change.before} />
        <NoteValue label={t("toolbar.exchange.after")} note={change.after} />
      </div>
    </article>
  );
}

function NoteValue({ label, note }: { label: string; note: ModNote }) {
  const { t } = useTranslation();
  const color = MOD_COLORS.find((color) => color === note.color);
  return (
    <div className="min-w-0 space-y-1 break-words">
      <p className="text-xs font-medium text-muted-foreground">{label}</p>
      <p>
        {t("mods.notes.color")}: {color ? t(`mods.colors.${color}`) : t("mods.notes.clear")}
      </p>
      <p>{note.tags.join(", ")}</p>
      <p className="whitespace-pre-wrap">{note.comment}</p>
    </div>
  );
}
