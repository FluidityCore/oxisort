import { useTranslation } from "react-i18next";

import { ConfirmModsDialog, type PendingModAction } from "@/components/mods/ConfirmModsDialog";
import type { ModsById } from "@/lib/types";

type DeleteModsDialogProps = {
  deletion: PendingModAction;
  mods: ModsById;
};

/** Asks before moving the mods of `deletion.pending` to the recycle bin. */
export function DeleteModsDialog({ deletion, mods }: DeleteModsDialogProps) {
  const { t } = useTranslation();
  return (
    <ConfirmModsDialog
      action={deletion}
      mods={mods}
      title={(count) => t("mods.deleteDialog.title", { count })}
      description={t("mods.deleteDialog.description")}
      confirmLabel={t("common.delete")}
      listTestId="delete-list"
    />
  );
}
