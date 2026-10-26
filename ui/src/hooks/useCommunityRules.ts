import { t } from "i18next";
import { useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Updates the community rules, then calls `onUpdated` (e.g. to rescan). */
export function useCommunityRules(gameId: string, onUpdated: () => void) {
  const [updating, setUpdating] = useState(false);

  const update = async () => {
    setUpdating(true);
    const result = await commands.updateCommunityRules(gameId);
    setUpdating(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    toast.success(t("rules.community.updated", { count: result.data }));
    onUpdated();
  };

  return { updating, update };
}
