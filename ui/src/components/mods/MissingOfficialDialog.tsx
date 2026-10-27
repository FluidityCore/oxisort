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
import type { useOfficialContentCheck } from "@/hooks/useOfficialContentCheck";

type MissingOfficialDialogProps = {
  check: Pick<ReturnType<typeof useOfficialContentCheck>, "missing" | "saveAnyway" | "cancel">;
};

/** Warns that the list needs official content that isn't installed, and offers to save anyway. */
export function MissingOfficialDialog({ check }: MissingOfficialDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={check.missing.length > 0} onOpenChange={(open) => !open && check.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("mods.officialContent.title")}</AlertDialogTitle>
          <AlertDialogDescription>
            {t("mods.officialContent.description", { ids: check.missing.join(", ") })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={check.saveAnyway}>
            {t("mods.officialContent.saveAnyway")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
