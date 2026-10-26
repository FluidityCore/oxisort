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
import type { useLaunch } from "@/hooks/useLaunch";

type LaunchDialogProps = { launch: ReturnType<typeof useLaunch> };

/** Asked before launching with unsaved changes: the game reads the saved list. */
export function LaunchDialog({ launch }: LaunchDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={launch.asking} onOpenChange={(next) => !next && launch.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("settings.launchDialog.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("settings.launchDialog.description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={launch.cancel}>{t("common.cancel")}</AlertDialogCancel>
          <Button variant="outline" onClick={launch.launchWithoutSaving}>
            {t("settings.launchDialog.withoutSaving")}
          </Button>
          <AlertDialogAction onClick={launch.saveAndLaunch}>
            {t("settings.launchDialog.saveAndLaunch")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
