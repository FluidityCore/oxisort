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

/** Asked when continuing the latest save would load its own mod list, not the launched one. */
export function DifferingSaveDialog({ launch }: RunningGameDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog
      open={launch.differingSave !== null}
      onOpenChange={(open) => !open && launch.cancelDifferingSave()}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("settings.differingSave.title")}</AlertDialogTitle>
          <AlertDialogDescription>
            {t("settings.differingSave.description", { save: launch.differingSave })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={launch.cancelDifferingSave}>
            {t("common.cancel")}
          </AlertDialogCancel>
          <Button variant="outline" onClick={launch.launchDespiteSave}>
            {t("settings.differingSave.launchAnyway")}
          </Button>
          <AlertDialogAction onClick={launch.writeSaveAndLaunch}>
            {t("settings.differingSave.writeAndLaunch")}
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
