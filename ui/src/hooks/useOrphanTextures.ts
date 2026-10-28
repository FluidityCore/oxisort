import { t } from "i18next";
import { useEffect } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Games whose orphan textures were already cleaned since the app started. */
const cleanedGames = new Set<string>();

/**
 * Deletes the .dds textures without a .png from the local and Workshop mods
 * once the game's list has loaded, if the user asked for it in Settings. The
 * backend does nothing when the option is off.
 */
export function useStartupOrphanCleanup(gameId: string, loaded: boolean): void {
  useEffect(() => {
    if (!loaded || cleanedGames.has(gameId)) return;
    cleanedGames.add(gameId);
    void commands.deleteOrphanTextures(gameId).then((result) => {
      if (result.status === "error") toast.error(describeError(result.error));
      else if (result.data.deleted > 0) {
        toast.success(t("textures.orphansDeleted", { count: result.data.deleted }));
      }
    });
  }, [gameId, loaded]);
}
