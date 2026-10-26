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
import type { useUnsavedGuard } from "@/hooks/useUnsavedGuard";

type DiscardChangesDialogProps = {
  discard: Pick<ReturnType<typeof useUnsavedGuard>, "asking" | "confirm" | "cancel">;
};

export function DiscardChangesDialog({ discard }: DiscardChangesDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={discard.asking} onOpenChange={(next) => !next && discard.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("settings.discard.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("settings.discard.description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={discard.cancel}>
            {t("settings.discard.keep")}
          </AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={discard.confirm}>
            {t("settings.discard.confirm")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
