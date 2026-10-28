import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { Snapshot } from "@/lib/types";

/** Exports a saved list as a mod list file, the way File > Export does. */
export function useExportSnapshot(gameId: string) {
  return async (snapshot: Snapshot) => {
    const result = await commands.exportModList(gameId, snapshot.active);
    if (result.status === "error") {
      toast.error(describeError(result.error));
    } else if (result.data) {
      toast.success(
        t("app.listFiles.exported", { count: snapshot.active.length, path: result.data }),
      );
    }
  };
}
