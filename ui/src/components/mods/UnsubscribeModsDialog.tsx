import { ConfirmModsDialog, type PendingModAction } from "@/components/mods/ConfirmModsDialog";
import type { ModsById } from "@/lib/types";

type UnsubscribeModsDialogProps = {
  unsubscription: PendingModAction;
  mods: ModsById;
};

/** Asks before unsubscribing from the Workshop mods of `unsubscription.pending`. */
export function UnsubscribeModsDialog({ unsubscription, mods }: UnsubscribeModsDialogProps) {
  return (
    <ConfirmModsDialog
      action={unsubscription}
      mods={mods}
      title={(count) => `Unsubscribe from ${count === 1 ? "this mod" : `${count} mods`}?`}
      description="Steam will remove their files."
      confirmLabel="Unsubscribe"
      listTestId="unsubscribe-list"
    />
  );
}
