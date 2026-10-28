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

/** Asked when todds failed before the launch: the game can still start without its textures. */
export function ToddsFailedDialog({ launch }: RunningGameDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog
      open={launch.toddsFailure !== null}
      onOpenChange={(open) => !open && launch.cancelToddsFailure()}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("textures.beforeLaunch.failedTitle")}</AlertDialogTitle>
          <AlertDialogDescription>
            {t("textures.beforeLaunch.failedDescription", { error: launch.toddsFailure })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={launch.cancelToddsFailure}>
            {t("common.cancel")}
          </AlertDialogCancel>
          <AlertDialogAction onClick={launch.launchDespiteTodds}>
            {t("textures.beforeLaunch.launchAnyway")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
