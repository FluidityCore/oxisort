import { t } from "i18next";
import { useState } from "react";
import { toast } from "sonner";

import { commands, type SteamUtility } from "@/bindings";
import { describeError } from "@/lib/messages";

/** A utility waiting for the user's confirmation, with what it would delete or ask Steam to do. */
export type PendingUtility = { utility: SteamUtility; items: string[] };

/**
 * The Steam utilities of the troubleshooting dialog. Asking for one only
 * previews it: it runs once the user confirms what it lists.
 */
export function useSteamUtilities(gameId: string) {
  const [pending, setPending] = useState<PendingUtility | null>(null);

  const request = async (utility: SteamUtility) => {
    const result = await commands.previewSteamUtility(gameId, utility);
    if (result.status === "error") toast.error(describeError(result.error));
    else if (result.data.length === 0) toast.info(t("troubleshooting.steam.nothing"));
    else setPending({ utility, items: result.data });
  };

  const run = async (utility: SteamUtility) => {
    const result = await commands.runSteamUtility(gameId, utility);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    for (const failure of result.data.failed)
      toast.error(
        t("troubleshooting.steam.deleteFailed", { file: failure.file, reason: failure.reason }),
      );
    const count = utility === "RepairLibrary" ? result.data.opened : result.data.removed;
    toast.success(t(`troubleshooting.steam.utilities.${utility}.done`, { count }));
  };

  const confirm = () => {
    if (pending) void run(pending.utility);
    setPending(null);
  };

  return {
    pending,
    request: (utility: SteamUtility) => void request(utility),
    confirm,
    cancel: () => setPending(null),
  };
}
