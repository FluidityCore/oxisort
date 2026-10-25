import { ConfirmModsDialog, type PendingModAction } from "@/components/mods/ConfirmModsDialog";
import type { ModsById } from "@/lib/types";

type DeleteModsDialogProps = {
  deletion: PendingModAction;
  mods: ModsById;
};

/** Asks before moving the mods of `deletion.pending` to the recycle bin. */
export function DeleteModsDialog({ deletion, mods }: DeleteModsDialogProps) {
  return (
    <ConfirmModsDialog
      action={deletion}
      mods={mods}
      title={(count) => `Delete ${count === 1 ? "this mod" : `${count} mods`}?`}
      description="Their folders are moved to the recycle bin and the mod list is scanned again."
      confirmLabel="Delete"
      listTestId="delete-list"
    />
  );
}
