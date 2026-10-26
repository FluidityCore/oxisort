import i18n from "i18next";
import { CircleCheck, Download, ExternalLink } from "lucide-react";
import { useTranslation } from "react-i18next";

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
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("updates.dialog.title")}</DialogTitle>
          <DialogDescription>{t("updates.dialog.description")}</DialogDescription>
        </DialogHeader>
        {updates.length === 0 ? (
          <p className="flex items-center gap-2 py-6 text-sm text-muted-foreground">
            <CircleCheck className="size-4" /> {t("updates.dialog.upToDate")}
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
              <Download /> {t("updates.dialog.updateWithSteamcmd")}
            </Button>
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  );
}

function formatDate(seconds: number): string {
  return new Date(seconds * 1000).toLocaleDateString(i18n.language);
}

type UpdateRowProps = { update: ModUpdate; onOpenPage: (modId: string) => void };

function UpdateRow({ update, onOpenPage }: UpdateRowProps) {
  const { t } = useTranslation();
  return (
    <li className="flex items-center gap-3 py-2 text-sm" data-testid="update-entry">
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">{update.title}</p>
        <p className="text-xs text-muted-foreground">
          {t("updates.row.dates", {
            installed: formatDate(update.local_updated),
            latest: formatDate(update.remote_updated),
          })}
        </p>
      </div>
      <Button variant="outline" size="sm" onClick={() => onOpenPage(update.mod_id)}>
        <ExternalLink /> {t("updates.row.openPage")}
      </Button>
    </li>
  );
}
