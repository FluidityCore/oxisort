import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import { workshopSiblings } from "@/lib/modOptions";
import type { ModsById } from "@/lib/types";

/**
 * Unsubscribes from Workshop mods after the user confirms: `request` opens the
 * dialog for those ids, `confirm` asks Steam, reports and calls `onUnsubscribed`. The report
 * counts the other mods of their Workshop items too, since Steam removes them as well.
 */
export function useUnsubscribeMods(gameId: string, mods: ModsById, onUnsubscribed: () => void) {
  const [pending, setPending] = useState<string[]>([]);

  const confirm = async () => {
    const ids = pending;
    setPending([]);
    const progress = toast.loading(t("mods.toast.unsubscribing"));
    const result = await commands.unsubscribeMods(gameId, ids);
    toast.dismiss(progress);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    const { unsubscribed, failed } = result.data;
    const leaving = unsubscribed.length + workshopSiblings(unsubscribed, mods).length;
    if (unsubscribed.length > 0) toast.success(t("mods.toast.unsubscribed", { count: leaving }));
    for (const failure of failed)
      toast.error(
        t("mods.toast.unsubscribeFailed", { id: failure.mod_id, reason: failure.reason }),
      );
    if (unsubscribed.length > 0) onUnsubscribed();
  };

  return { pending, request: setPending, confirm, cancel: () => setPending([]) };
}
