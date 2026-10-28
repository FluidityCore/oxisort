import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/**
 * Deletes mods after the user confirms: `request` opens the dialog for those
 * ids, `confirm` moves them to the recycle bin, reports and calls `onDeleted`.
 * `remove` says what the ids are: mod ids, or folder paths (`deleteModFolders`).
 */
export function useDeleteMods(
  gameId: string,
  onDeleted: () => void,
  remove: typeof commands.deleteMods = commands.deleteMods,
) {
  const [pending, setPending] = useState<string[]>([]);

  const confirm = async () => {
    const ids = pending;
    setPending([]);
    const result = await remove(gameId, ids);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    const { deleted, failed } = result.data;
    if (deleted.length > 0) toast.success(t("mods.toast.movedToBin", { count: deleted.length }));
    for (const failure of failed)
      toast.error(t("mods.toast.deleteFailed", { id: failure.mod_id, reason: failure.reason }));
    if (deleted.length > 0) onDeleted();
  };

  return { pending, request: setPending, confirm, cancel: () => setPending([]) };
}
