import { useTranslation } from "react-i18next";

import { ConfirmModsDialog, type PendingModAction } from "@/components/mods/ConfirmModsDialog";
import { useWorkshopSiblings } from "@/components/mods/WorkshopSiblings";
import type { ModsById } from "@/lib/types";

type UnsubscribeModsDialogProps = {
  unsubscription: PendingModAction;
  mods: ModsById;
  /** Ids of the active list, to mark the other mods that leave with an item. */
  active: readonly string[];
};

/**
 * Asks before unsubscribing from the Workshop mods of `unsubscription.pending`. When their
 * items hold other mods, it names them too and waits until the user accepts that they leave.
 */
export function UnsubscribeModsDialog({
  unsubscription,
  mods,
  active,
}: UnsubscribeModsDialogProps) {
  const { t } = useTranslation();
  const { action, canConfirm, notice } = useWorkshopSiblings(unsubscription, mods, active);
  return (
    <ConfirmModsDialog
      action={action}
      mods={mods}
      title={(count) => t("mods.unsubscribeDialog.title", { count })}
      description={t("mods.unsubscribeDialog.description")}
      confirmLabel={t("mods.unsubscribeDialog.confirm")}
      listTestId="unsubscribe-list"
      canConfirm={canConfirm}
    >
      {notice}
    </ConfirmModsDialog>
  );
}
