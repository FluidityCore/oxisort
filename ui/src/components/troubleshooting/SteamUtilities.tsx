import { TriangleAlert } from "lucide-react";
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
import {
  TroubleshootingRow,
  TroubleshootingSection,
} from "@/components/troubleshooting/TroubleshootingRow";
import type { useSteamUtilities } from "@/hooks/useSteamUtilities";

type SteamUtilitiesProps = { steam: ReturnType<typeof useSteamUtilities> };

const UTILITIES: SteamUtility[] = [
  "ResetGameFiles",
  "ResetWorkshopMods",
  "ClearDownloadCache",
  "RepairLibrary",
  "CleanOrphanEntries",
];

/** Fixes that delete for good and make Steam download it all again, so they stand out. */
const PERMANENT: SteamUtility[] = ["ResetGameFiles", "ResetWorkshopMods"];

/** The fixes that delete files or ask Steam to verify and download again; each one confirms first. */
export function SteamUtilities({ steam }: SteamUtilitiesProps) {
  const { t } = useTranslation();
  return (
    <>
      <TroubleshootingSection
        id="troubleshooting-steam"
        title={t("troubleshooting.steam.title")}
        description={
          <p className="flex max-w-[60ch] items-start gap-2 text-sm text-muted-foreground">
            <TriangleAlert className="mt-0.5 size-4 shrink-0 text-warning" aria-hidden="true" />
            {t("troubleshooting.steam.description")}
          </p>
        }
      >
        {UTILITIES.map((utility) => (
          <TroubleshootingRow
            key={utility}
            label={t(`troubleshooting.steam.utilities.${utility}.label`)}
            description={t(`troubleshooting.steam.utilities.${utility}.description`)}
            action={
              <Button
                variant={PERMANENT.includes(utility) ? "destructive" : "outline"}
                size="sm"
                onClick={() => steam.request(utility)}
              >
                {t(`troubleshooting.steam.utilities.${utility}.button`)}
              </Button>
            }
          />
        ))}
      </TroubleshootingSection>
      <ConfirmUtilityDialog steam={steam} />
    </>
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
