import { Download, Trash2, UserMinus } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";

import { DeleteModsDialog } from "@/components/mods/DeleteModsDialog";
import { UnsubscribeModsDialog } from "@/components/mods/UnsubscribeModsDialog";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { AcfTable } from "@/components/workshop/AcfTable";
import { useDeleteMods } from "@/hooks/useDeleteMods";
import { useUnsubscribeMods } from "@/hooks/useUnsubscribeMods";
import { useWorkshopAcf } from "@/hooks/useWorkshopAcf";
import type { ScanResult } from "@/lib/types";
import { modsById } from "@/lib/workshopAcf";

type AcfDialogProps = {
  gameId: string;
  scan: ScanResult | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Called after mods were removed, so the scan and this list catch up. */
  onRescan: () => void;
};

/**
 * What Steam and SteamCMD recorded as installed from the Workshop. Entries are
 * removed only by removing their mods: unsubscribing for Steam's, deleting for
 * SteamCMD's. The `.acf` files themselves are never edited.
 */
export function AcfDialog({ gameId, scan, open, onOpenChange, onRescan }: AcfDialogProps) {
  const { t, i18n } = useTranslation();
  const format = useMemo(
    () => ({ locale: i18n.language, yes: t("acf.yes"), no: t("acf.no") }),
    [i18n.language, t],
  );
  const acf = useWorkshopAcf(gameId, scan, open, format);
  const mods = useMemo(() => modsById(scan?.report.mods ?? []), [scan]);
  const deletion = useDeleteMods(gameId, onRescan);
  const unsubscription = useUnsubscribeMods(gameId, onRescan);
  const { unsubscribe, remove } = acf.selection;
  return (
    <>
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogContent className="sm:max-w-5xl">
          <DialogHeader>
            <DialogTitle>{t("acf.title")}</DialogTitle>
            <DialogDescription>{t("acf.description")}</DialogDescription>
          </DialogHeader>
          <AcfTable acf={acf} format={format} />
          <p className="text-xs text-muted-foreground" data-testid="acf-count">
            {t("acf.count", { shown: acf.visible.length, total: acf.total })}
          </p>
          <DialogFooter className="flex-wrap">
            <Button
              variant="outline"
              disabled={acf.visible.length === 0}
              onClick={() => void acf.exportCsv()}
              data-testid="acf-export"
            >
              <Download /> {t("acf.export")}
            </Button>
            <Button
              variant="outline"
              disabled={unsubscribe.length === 0}
              onClick={() => unsubscription.request(unsubscribe)}
              data-testid="acf-unsubscribe"
            >
              <UserMinus /> {t("acf.unsubscribeSelected", { count: unsubscribe.length })}
            </Button>
            <Button
              variant="destructive"
              disabled={remove.length === 0}
              onClick={() => deletion.request(remove)}
              data-testid="acf-delete"
            >
              <Trash2 /> {t("acf.deleteSelected", { count: remove.length })}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <UnsubscribeModsDialog unsubscription={unsubscription} mods={mods} />
      <DeleteModsDialog deletion={deletion} mods={mods} />
    </>
  );
}
