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
import type { PendingModAction } from "@/components/mods/ConfirmModsDialog";

/** Asks before moving the folders of `deletion.pending` (paths) to the recycle bin. */
export function DeleteFoldersDialog({ deletion }: { deletion: PendingModAction }) {
  const { t } = useTranslation();
  const { pending } = deletion;
  return (
    <AlertDialog open={pending.length > 0} onOpenChange={(open) => !open && deletion.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {t("integrity.delete.title", { count: pending.length })}
          </AlertDialogTitle>
          <AlertDialogDescription>{t("integrity.delete.description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="max-h-48 overflow-y-auto text-sm" data-testid="delete-folders-list">
          {pending.map((path) => (
            <li key={path} className="break-all">
              {path}
            </li>
          ))}
        </ul>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={() => void deletion.confirm()}>
            {t("common.delete")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
