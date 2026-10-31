import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from "@/components/ui/dialog";
import { useCollectionExport } from "@/hooks/useCollectionExport";
import type { CollectionExport } from "@/hooks/useCollectionExport";
import type { Visibility } from "@/bindings";

type Props = { gameId: string; activeIds: string[]; onClose: () => void };

export function ExportCollectionDialog({ gameId, activeIds, onClose }: Props) {
  const { t } = useTranslation();
  const exportState = useCollectionExport(gameId, activeIds, onClose);
  const { busy, selection } = exportState;
  return (
    <Dialog open onOpenChange={(open) => !open && !busy && onClose()}>
      <DialogContent showCloseButton={!busy}>
        <DialogHeader>
          <DialogTitle>{t("workshop.export.menu")}</DialogTitle>
          <DialogDescription>{t("workshop.export.description")}</DialogDescription>
        </DialogHeader>
        <form
          className="grid gap-4"
          onSubmit={(event) => {
            event.preventDefault();
            void exportState.submit();
          }}
        >
          <fieldset disabled={busy} className="grid gap-4">
            <CollectionFields state={exportState} />
            <CollectionOptions state={exportState} />
          </fieldset>
          {selection && <SelectionNotice selection={selection} />}
          <CollectionFooter state={exportState} onClose={onClose} />
        </form>
      </DialogContent>
    </Dialog>
  );
}

function CollectionFooter({ state, onClose }: { state: CollectionExport; onClose: () => void }) {
  const { t } = useTranslation();
  const { busy, selection, details } = state;
  return (
    <DialogFooter>
      <Button type="button" variant="outline" disabled={busy} onClick={onClose}>
        {t("common.cancel")}
      </Button>
      <Button type="submit" disabled={busy || !selection?.items.length || !details.title.trim()}>
        {t(busy ? "workshop.export.progress" : "workshop.export.confirm")}
      </Button>
    </DialogFooter>
  );
}

function CollectionFields({ state }: { state: CollectionExport }) {
  const { t } = useTranslation();
  const { details, setDetails } = state;
  return (
    <>
      <div className="grid gap-2">
        <label className="text-sm font-medium" htmlFor="collection-title">
          {t("workshop.export.title")}
        </label>
        <Input
          id="collection-title"
          value={details.title}
          maxLength={128}
          required
          onChange={(event) => setDetails({ ...details, title: event.target.value })}
        />
      </div>
      <div className="grid gap-2">
        <label className="text-sm font-medium" htmlFor="collection-description">
          {t("workshop.export.body")}
        </label>
        <textarea
          className="min-h-24 rounded-md border bg-background px-3 py-2 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          id="collection-description"
          value={details.description}
          maxLength={8000}
          onChange={(event) => setDetails({ ...details, description: event.target.value })}
        />
      </div>
    </>
  );
}

function CollectionOptions({ state }: { state: CollectionExport }) {
  const { t } = useTranslation();
  const { details, setDetails } = state;
  return (
    <>
      <div className="grid gap-2">
        <label className="text-sm font-medium" htmlFor="collection-visibility">
          {t("workshop.export.visibility")}
        </label>
        <select
          id="collection-visibility"
          className="h-9 rounded-md border bg-background px-3 text-sm"
          value={details.visibility}
          onChange={(event) =>
            setDetails({ ...details, visibility: event.target.value as Visibility })
          }
        >
          {(["private", "friends_only", "public"] as const).map((value) => (
            <option key={value} value={value}>
              {t(`workshop.export.${value}`)}
            </option>
          ))}
        </select>
      </div>
      <UpdateOption state={state} />
    </>
  );
}

function UpdateOption({ state }: { state: CollectionExport }) {
  const { t } = useTranslation();
  const { savedId, update, setUpdate } = state;
  return (
    savedId && (
      <label className="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          checked={update}
          onChange={(event) => setUpdate(event.target.checked)}
        />
        {t("workshop.export.update", { id: savedId })}
      </label>
    )
  );
}

function SelectionNotice({ selection }: { selection: NonNullable<CollectionExport["selection"]> }) {
  const { t } = useTranslation();
  return (
    <div className="grid gap-2 text-sm" aria-live="polite">
      <p>
        {t(selection.items.length ? "workshop.export.count" : "workshop.export.empty", {
          count: selection.items.length,
        })}
      </p>
      {selection.excluded.length > 0 && (
        <>
          <p className="text-warning">
            {t("workshop.export.excluded", { count: selection.excluded.length })}
          </p>
          <p className="max-h-28 overflow-y-auto text-muted-foreground">
            {selection.excluded.join(", ")}
          </p>
        </>
      )}
    </div>
  );
}
