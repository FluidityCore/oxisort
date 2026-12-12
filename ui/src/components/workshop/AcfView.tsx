import { Download, Trash2, UserMinus } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";

import { DeleteModsDialog } from "@/components/mods/DeleteModsDialog";
import { UnsubscribeModsDialog } from "@/components/mods/UnsubscribeModsDialog";
import { Button } from "@/components/ui/button";
import { AcfTable } from "@/components/workshop/AcfTable";
import { useDeleteMods } from "@/hooks/useDeleteMods";
import { useUnsubscribeMods } from "@/hooks/useUnsubscribeMods";
import { useWorkshopAcf } from "@/hooks/useWorkshopAcf";
import type { ScanResult } from "@/lib/types";
import { modsById } from "@/lib/workshopAcf";

type AcfViewProps = {
  gameId: string;
  scan: ScanResult | null;
  /** Called after mods were removed, so the scan and this list catch up. */
  onRescan: () => void;
};

/**
 * The Workshop tab: what Steam and SteamCMD recorded as installed from the Workshop. Entries are
 * removed only by removing their mods: unsubscribing for Steam's, deleting for
 * SteamCMD's. The `.acf` files themselves are never edited.
 */
export function AcfView({ gameId, scan, onRescan }: AcfViewProps) {
  const { t, i18n } = useTranslation();
  const format = useMemo(
    () => ({ locale: i18n.language, yes: t("acf.yes"), no: t("acf.no") }),
    [i18n.language, t],
  );
  const acf = useWorkshopAcf(gameId, scan, true, format);
  const mods = useMemo(() => modsById(scan?.report.mods ?? []), [scan]);
  const deletion = useDeleteMods(gameId, onRescan);
  const unsubscription = useUnsubscribeMods(gameId, mods, onRescan);
  const { unsubscribe, remove } = acf.selection;
  return (
    <>
      <main
        className="flex min-h-0 flex-1 flex-col gap-4 px-6 py-5"
        aria-labelledby="acf-title"
        data-testid="acf-view"
      >
        <header className="flex flex-col gap-1">
          <h2 id="acf-title" className="text-xl font-semibold">
            {t("acf.title")}
          </h2>
          <p className="max-w-[65ch] text-sm text-muted-foreground">{t("acf.description")}</p>
        </header>
        <AcfTable acf={acf} format={format} />
        <p className="text-xs text-muted-foreground" data-testid="acf-count">
          {t("acf.count", { shown: acf.visible.length, total: acf.total })}
        </p>
        <AcfActions
          acf={acf}
          onUnsubscribe={() => unsubscription.request(unsubscribe)}
          onDelete={() => deletion.request(remove)}
        />
      </main>
      <UnsubscribeModsDialog
        unsubscription={unsubscription}
        mods={mods}
        active={scan?.active ?? []}
      />
      <DeleteModsDialog deletion={deletion} mods={mods} />
    </>
  );
}

type AcfActionsProps = {
  acf: ReturnType<typeof useWorkshopAcf>;
  onUnsubscribe: () => void;
  onDelete: () => void;
};

/** Export what is shown, or remove the selected items' mods the way each was installed. */
function AcfActions({ acf, onUnsubscribe, onDelete }: AcfActionsProps) {
  const { t } = useTranslation();
  const { unsubscribe, remove } = acf.selection;
  return (
    <div className="flex flex-wrap justify-end gap-2">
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
        onClick={onUnsubscribe}
        data-testid="acf-unsubscribe"
      >
        <UserMinus /> {t("acf.unsubscribeSelected", { count: unsubscribe.length })}
      </Button>
      <Button
        variant="destructive"
        disabled={remove.length === 0}
        onClick={onDelete}
        data-testid="acf-delete"
      >
        <Trash2 /> {t("acf.deleteSelected", { count: remove.length })}
      </Button>
    </div>
  );
}
