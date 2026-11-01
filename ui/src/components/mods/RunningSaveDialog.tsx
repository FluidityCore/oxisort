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
import type { useRunningSaveGuard } from "@/hooks/useRunningSaveGuard";

type RunningSaveDialogProps = {
  guard: Pick<ReturnType<typeof useRunningSaveGuard>, "running" | "saveAnyway" | "cancel">;
};

/** Warns that the running game will overwrite the saved list when it closes. */
export function RunningSaveDialog({ guard }: RunningSaveDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={guard.running !== null} onOpenChange={(open) => !open && guard.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {t("mods.runningSave.title", { game: guard.running })}
          </AlertDialogTitle>
          <AlertDialogDescription>
            {t("mods.runningSave.description", { game: guard.running })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={guard.saveAnyway}>
            {t("mods.runningSave.saveAnyway")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
