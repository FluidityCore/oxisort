import { useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/**
 * Deletes mods after the user confirms: `request` opens the dialog for those
 * ids, `confirm` moves them to the recycle bin, reports and calls `onDeleted`.
 */
export function useDeleteMods(gameId: string, onDeleted: () => void) {
  const [pending, setPending] = useState<string[]>([]);

  const confirm = async () => {
    const ids = pending;
    setPending([]);
    const result = await commands.deleteMods(gameId, ids);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    const { deleted, failed } = result.data;
    if (deleted.length > 0) toast.success(`Moved ${deleted.length} mods to the recycle bin`);
    for (const failure of failed)
      toast.error(`Couldn't delete ${failure.mod_id}: ${failure.reason}`);
    if (deleted.length > 0) onDeleted();
  };

  return { pending, request: setPending, confirm, cancel: () => setPending([]) };
}
