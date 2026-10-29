import { useTranslation } from "react-i18next";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import type { SteamUtility } from "@/bindings";
import type { useSteamUtilities } from "@/hooks/useSteamUtilities";

type SteamUtilitiesProps = { steam: ReturnType<typeof useSteamUtilities> };

const UTILITIES: SteamUtility[] = [
  "ResetGameFiles",
  "ResetWorkshopMods",
  "ClearDownloadCache",
  "RepairLibrary",
  "CleanOrphanEntries",
];

/** The fixes that delete files or ask Steam to verify and download again; each one confirms first. */
export function SteamUtilities({ steam }: SteamUtilitiesProps) {
  const { t } = useTranslation();
  return (
    <section className="flex flex-col gap-3 border-t pt-4">
      <div>
        <h3 className="text-sm font-semibold">{t("troubleshooting.steam.title")}</h3>
        <p className="text-xs text-muted-foreground">{t("troubleshooting.steam.description")}</p>
      </div>
      <ul className="flex flex-col gap-3">
        {UTILITIES.map((utility) => (
          <li key={utility} className="flex items-start gap-3 text-sm">
            <div className="min-w-0 flex-1">
              <p className="font-medium">{t(`troubleshooting.steam.utilities.${utility}.label`)}</p>
              <p className="text-xs text-muted-foreground">
                {t(`troubleshooting.steam.utilities.${utility}.description`)}
              </p>
            </div>
            <Button variant="outline" size="sm" onClick={() => steam.request(utility)}>
              {t(`troubleshooting.steam.utilities.${utility}.button`)}
            </Button>
          </li>
        ))}
      </ul>
      <ConfirmUtilityDialog steam={steam} />
    </section>
  );
}

function ConfirmUtilityDialog({ steam }: SteamUtilitiesProps) {
  const { t } = useTranslation();
  const { pending, confirm, cancel } = steam;
  const key = `troubleshooting.steam.utilities.${pending?.utility ?? "ResetGameFiles"}` as const;
  return (
    <AlertDialog open={pending !== null} onOpenChange={(next) => !next && cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t(`${key}.confirmTitle`)}</AlertDialogTitle>
          <AlertDialogDescription>{t(`${key}.confirmBody`)}</AlertDialogDescription>
        </AlertDialogHeader>
        <p className="text-sm font-medium">
          {t("troubleshooting.steam.itemCount", { count: pending?.items.length ?? 0 })}
        </p>
        <ul className="max-h-48 overflow-y-auto text-sm" data-testid="steam-utility-items">
          {pending?.items.map((item) => (
            <li key={item} className="break-all">
              {item}
            </li>
          ))}
        </ul>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={cancel}>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={confirm}>{t(`${key}.action`)}</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
