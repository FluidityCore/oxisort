import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/**
 * Unsubscribes from Workshop mods after the user confirms: `request` opens the
 * dialog for those ids, `confirm` asks Steam, reports and calls `onUnsubscribed`.
 */
export function useUnsubscribeMods(gameId: string, onUnsubscribed: () => void) {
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
    if (unsubscribed.length > 0)
      toast.success(t("mods.toast.unsubscribed", { count: unsubscribed.length }));
    for (const failure of failed)
      toast.error(
        t("mods.toast.unsubscribeFailed", { id: failure.mod_id, reason: failure.reason }),
      );
    if (unsubscribed.length > 0) onUnsubscribed();
  };

  return { pending, request: setPending, confirm, cancel: () => setPending([]) };
}
