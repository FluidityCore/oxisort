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
import type { useSaveList } from "@/hooks/useSaveList";

type DamagedFileDialogProps = {
  save: Pick<ReturnType<typeof useSaveList>, "damaged" | "regenerate" | "dismissDamaged">;
};

/** Explains that the game's list file is damaged and offers to regenerate it from the current list. */
export function DamagedFileDialog({ save }: DamagedFileDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog
      open={save.damaged !== null}
      onOpenChange={(open) => !open && save.dismissDamaged()}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("mods.damagedFile.title")}</AlertDialogTitle>
          <AlertDialogDescription>
            {t("mods.damagedFile.description", {
              path: save.damaged?.path,
              detail: save.damaged?.message,
            })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={() => void save.regenerate()}>
            {t("mods.damagedFile.regenerate")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
