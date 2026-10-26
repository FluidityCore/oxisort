import { useTranslation } from "react-i18next";

import { ConfirmModsDialog, type PendingModAction } from "@/components/mods/ConfirmModsDialog";
import type { ModsById } from "@/lib/types";

type UnsubscribeModsDialogProps = {
  unsubscription: PendingModAction;
  mods: ModsById;
};

/** Asks before unsubscribing from the Workshop mods of `unsubscription.pending`. */
export function UnsubscribeModsDialog({ unsubscription, mods }: UnsubscribeModsDialogProps) {
  const { t } = useTranslation();
  return (
    <ConfirmModsDialog
      action={unsubscription}
      mods={mods}
      title={(count) => t("mods.unsubscribeDialog.title", { count })}
      description={t("mods.unsubscribeDialog.description")}
      confirmLabel={t("mods.unsubscribeDialog.confirm")}
      listTestId="unsubscribe-list"
    />
  );
}
