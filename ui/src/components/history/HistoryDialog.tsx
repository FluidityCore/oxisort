import { History } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { HistoryLimit } from "@/components/history/HistoryLimit";
import { SnapshotCompare } from "@/components/history/SnapshotCompare";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { useExportSnapshot } from "@/hooks/useExportSnapshot";
import { useHistory } from "@/hooks/useHistory";
import { useHistoryLimit } from "@/hooks/useHistoryLimit";
import { diffLists, formatSavedAt } from "@/lib/history";
import type { ModsById, Snapshot } from "@/lib/types";

type HistoryDialogProps = {
  gameId: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The list that saving would write now, to compare each snapshot with. */
  current: string[];
  /** The current scan, to tell which mods of a snapshot are installed. */
  mods: ModsById;
  onRestore: (snapshot: Snapshot) => void;
};

/** Two ids at most: picking a third drops the one picked first. */
function togglePicked(picked: string[], id: string): string[] {
  if (picked.includes(id)) return picked.filter((other) => other !== id);
  return [...picked, id].slice(-2);
}

/** The lists saved before, newest first: compare two, note, export or restore one. */
export function HistoryDialog({
  gameId,
  open,
  onOpenChange,
  current,
  mods,
  onRestore,
}: HistoryDialogProps) {
  const { t } = useTranslation();
  const { snapshots, saveNote } = useHistory(gameId, open);
  const { limit, change } = useHistoryLimit(gameId, open);
  const exportSnapshot = useExportSnapshot(gameId);
  const [picked, setPicked] = useState<string[]>([]);
  const chosen = (snapshots ?? []).filter((snapshot) => picked.includes(snapshot.id));
  // Ids are the save times, so they sort oldest first.
  const [older, newer] = [...chosen].sort((a, b) => a.id.localeCompare(b.id));

  const changeOpen = (next: boolean) => {
    if (!next) setPicked([]);
    onOpenChange(next);
  };

  return (
    <Dialog open={open} onOpenChange={changeOpen}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("history.dialog.title")}</DialogTitle>
          <DialogDescription>{t("history.dialog.description")}</DialogDescription>
        </DialogHeader>
        {older && newer && (
          <SnapshotCompare
            from={older.active}
            to={newer.active}
            mods={mods}
            title={t("history.compare.title", {
              from: formatSavedAt(older),
              to: formatSavedAt(newer),
            })}
          />
        )}
        <SnapshotList
          snapshots={snapshots}
          current={current}
          picked={picked}
          onPick={(id) => setPicked((now) => togglePicked(now, id))}
          onNote={saveNote}
          onExport={exportSnapshot}
          onRestore={onRestore}
        />
        {limit !== null && <HistoryLimit key={limit} limit={limit} onChange={change} />}
      </DialogContent>
    </Dialog>
  );
}

type RowActions = {
  picked: string[];
  onPick: (id: string) => void;
  onNote: (id: string, note: string) => void;
  onExport: (snapshot: Snapshot) => void;
  onRestore: (snapshot: Snapshot) => void;
};

type SnapshotListProps = RowActions & {
  snapshots: Snapshot[] | null;
  current: string[];
};

function SnapshotList({ snapshots, current, ...actions }: SnapshotListProps) {
  const { t } = useTranslation();
  if (snapshots === null) return null;
  if (snapshots.length === 0) {
    return (
      <p className="flex items-center gap-2 py-6 text-sm text-muted-foreground">
        <History className="size-4" /> {t("history.dialog.empty")}
      </p>
    );
  }
  return (
    <ul className="max-h-96 divide-y overflow-y-auto" data-testid="history-list">
      {snapshots.map((snapshot) => (
        <SnapshotRow key={snapshot.id} snapshot={snapshot} current={current} {...actions} />
      ))}
    </ul>
  );
}

type SnapshotRowProps = RowActions & { snapshot: Snapshot; current: string[] };

function SnapshotRow({ snapshot, current, picked, ...actions }: SnapshotRowProps) {
  const { t } = useTranslation();
  const { added, removed } = diffLists(snapshot.active, current);
  return (
    <li className="flex flex-col gap-1.5 py-2 text-sm" data-testid="history-entry">
      <div className="flex items-center gap-3">
        <Checkbox
          checked={picked.includes(snapshot.id)}
          onCheckedChange={() => actions.onPick(snapshot.id)}
          aria-label={t("history.row.compare")}
        />
        <div className="min-w-0 flex-1">
          <p className="font-medium">{formatSavedAt(snapshot)}</p>
          <p className="text-xs text-muted-foreground">
            {snapshot.game_version ? `v${snapshot.game_version} · ` : ""}
            {t("history.row.mods", { count: snapshot.active.length })}
          </p>
        </div>
        <span
          className="text-xs tabular-nums text-muted-foreground"
          aria-label={t("history.row.difference")}
        >
          +{added} / -{removed}
        </span>
        <Button variant="outline" size="sm" onClick={() => actions.onExport(snapshot)}>
          {t("history.row.export")}
        </Button>
        <Button variant="outline" size="sm" onClick={() => actions.onRestore(snapshot)}>
          {t("history.row.restore")}
        </Button>
      </div>
      <SnapshotNote snapshot={snapshot} onSave={actions.onNote} />
    </li>
  );
}

type SnapshotNoteProps = { snapshot: Snapshot; onSave: (id: string, note: string) => void };

/** The snapshot's note, saved when the field loses focus or Enter is pressed. */
function SnapshotNote({ snapshot, onSave }: SnapshotNoteProps) {
  const { t } = useTranslation();
  return (
    <Input
      defaultValue={snapshot.note}
      placeholder={t("history.row.notePlaceholder")}
      aria-label={t("history.row.note")}
      className="h-7 text-xs"
      onBlur={(event) => {
        if (event.target.value.trim() !== snapshot.note) onSave(snapshot.id, event.target.value);
      }}
      onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
    />
  );
}
