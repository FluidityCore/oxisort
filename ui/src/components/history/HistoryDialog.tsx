import { History } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useHistory } from "@/hooks/useHistory";
import { diffLists, formatSavedAt } from "@/lib/history";
import type { Snapshot } from "@/lib/types";

type HistoryDialogProps = {
  gameId: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The list that saving would write now, to compare each snapshot with. */
  current: string[];
  onRestore: (snapshot: Snapshot) => void;
};

/** The lists saved before, newest first, each one restorable. */
export function HistoryDialog({
  gameId,
  open,
  onOpenChange,
  current,
  onRestore,
}: HistoryDialogProps) {
  const snapshots = useHistory(gameId, open);
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>History</DialogTitle>
          <DialogDescription>
            Lists saved to the game. +N / -M is how many mods restoring one adds to and removes from
            the current list.
          </DialogDescription>
        </DialogHeader>
        <SnapshotList snapshots={snapshots} current={current} onRestore={onRestore} />
      </DialogContent>
    </Dialog>
  );
}

type SnapshotListProps = Pick<HistoryDialogProps, "current" | "onRestore"> & {
  snapshots: Snapshot[] | null;
};

function SnapshotList({ snapshots, current, onRestore }: SnapshotListProps) {
  if (snapshots === null) return null;
  if (snapshots.length === 0) {
    return (
      <p className="flex items-center gap-2 py-6 text-sm text-muted-foreground">
        <History className="size-4" /> No saved lists yet. Each Save adds one here.
      </p>
    );
  }
  return (
    <ul className="max-h-96 divide-y overflow-y-auto" data-testid="history-list">
      {snapshots.map((snapshot, index) => (
        <SnapshotRow
          key={`${snapshot.saved_at}-${index}`}
          snapshot={snapshot}
          current={current}
          onRestore={onRestore}
        />
      ))}
    </ul>
  );
}

type SnapshotRowProps = { snapshot: Snapshot; current: string[]; onRestore: (s: Snapshot) => void };

function SnapshotRow({ snapshot, current, onRestore }: SnapshotRowProps) {
  const { added, removed } = diffLists(snapshot.active, current);
  return (
    <li className="flex items-center gap-3 py-2 text-sm" data-testid="history-entry">
      <div className="min-w-0 flex-1">
        <p className="font-medium">{formatSavedAt(snapshot)}</p>
        <p className="text-xs text-muted-foreground">
          {snapshot.game_version ? `v${snapshot.game_version} · ` : ""}
          {snapshot.active.length} mods
        </p>
      </div>
      <span className="text-xs tabular-nums text-muted-foreground" aria-label="Difference">
        +{added} / -{removed}
      </span>
      <Button variant="outline" size="sm" onClick={() => onRestore(snapshot)}>
        Restore
      </Button>
    </li>
  );
}
