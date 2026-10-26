import { useTranslation } from "react-i18next";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import type { useLaunch } from "@/hooks/useLaunch";

type RunningGameDialogProps = { launch: ReturnType<typeof useLaunch> };

export function RunningGameDialog({ launch }: RunningGameDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog
      open={launch.runningGame !== null}
      onOpenChange={(open) => !open && launch.cancelRunning()}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {t("settings.runningGame.title", { game: launch.runningGame })}
          </AlertDialogTitle>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={launch.cancelRunning}>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={launch.launchAnyway}>
            {t("settings.runningGame.launchAnyway")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
