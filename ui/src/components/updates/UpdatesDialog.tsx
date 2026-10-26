import { CircleCheck, Download, ExternalLink } from "lucide-react";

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
import type { ModUpdate } from "@/lib/types";

type UpdatesDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  updates: ModUpdate[];
  onOpenPage: (modId: string) => void;
  /** Downloads the newer versions with SteamCMD; absent when the game can't use it. */
  onUpdate?: (items: WorkshopDownload[]) => Promise<boolean>;
};

/** Installed mods that have a newer version, with their dates and page. */
export function UpdatesDialog({
  open,
  onOpenChange,
  updates,
  onOpenPage,
  onUpdate,
}: UpdatesDialogProps) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Updates</DialogTitle>
          <DialogDescription>Installed mods that have a newer version available.</DialogDescription>
        </DialogHeader>
        {updates.length === 0 ? (
          <p className="flex items-center gap-2 py-6 text-sm text-muted-foreground">
            <CircleCheck className="size-4" /> All mods are up to date
          </p>
        ) : (
          <ul className="max-h-96 divide-y overflow-y-auto" data-testid="updates-list">
            {updates.map((update) => (
              <UpdateRow key={update.mod_id} update={update} onOpenPage={onOpenPage} />
            ))}
          </ul>
        )}
        {onUpdate && updates.length > 0 && (
          <DialogFooter>
            <Button
              onClick={() => {
                const items = updates.map(({ remote_id, title }) => ({
                  id: remote_id,
                  name: title,
                }));
                void onUpdate(items).then((started) => started && onOpenChange(false));
              }}
            >
              <Download /> Update with SteamCMD
            </Button>
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  );
}

function formatDate(seconds: number): string {
  return new Date(seconds * 1000).toLocaleDateString();
}

type UpdateRowProps = { update: ModUpdate; onOpenPage: (modId: string) => void };

function UpdateRow({ update, onOpenPage }: UpdateRowProps) {
  return (
    <li className="flex items-center gap-3 py-2 text-sm" data-testid="update-entry">
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">{update.title}</p>
        <p className="text-xs text-muted-foreground">
          Installed {formatDate(update.local_updated)} · Latest {formatDate(update.remote_updated)}
        </p>
      </div>
      <Button variant="outline" size="sm" onClick={() => onOpenPage(update.mod_id)}>
        <ExternalLink /> Open page
      </Button>
    </li>
  );
}
