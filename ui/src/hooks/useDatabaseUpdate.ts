import { t } from "i18next";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { commands, type DatabasesUpdate } from "@/bindings";
import { catalogUpdated } from "@/hooks/useCatalog";
import { listUpdated } from "@/hooks/useNoVersionWarning";
import { describeError } from "@/lib/messages";

/** Games whose databases were already updated since the app started. */
const updatedGames = new Set<string>();

/** Tells the rest of the app what changed, and reports each database that failed. */
function announce(result: DatabasesUpdate, onRulesUpdated: () => void) {
  for (const failure of result.failed) {
    toast.error(
      t("settings.databases.updateFailed", {
        name: t(`settings.databases.names.${failure.database}`),
        error: describeError(failure.error),
      }),
    );
  }
  if (result.updated.includes("catalog")) catalogUpdated();
  if (result.updated.includes("no_version_warning")) listUpdated();
  if (result.updated.includes("community_rules")) onRulesUpdated();
}

/**
 * Downloads the databases again, in the background, once the game's list has
 * loaded and the user asked for it in Settings. It never blocks the interface:
 * a database that fails only shows a toast. `onRulesUpdated` runs when new
 * community rules were cached, so the list can be scanned again with them.
 */
export function useStartupDatabaseUpdate(
  gameId: string,
  loaded: boolean,
  onRulesUpdated: () => void,
): void {
  const rulesUpdated = useRef(onRulesUpdated);
  useEffect(() => {
    rulesUpdated.current = onRulesUpdated;
  });

  useEffect(() => {
    if (!loaded || updatedGames.has(gameId)) return;
    updatedGames.add(gameId);
    void commands.getAppSettings().then(async (settings) => {
      if (!settings.update_databases_on_start) return;
      const result = await commands.updateDatabases(gameId);
      if (result.status === "error") toast.error(describeError(result.error));
      else announce(result.data, () => rulesUpdated.current());
    });
  }, [gameId, loaded]);
}

/** The "update databases on startup" option in Settings. */
export function useUpdateDatabasesOnStart() {
  const [enabled, setEnabled] = useState(false);

  useEffect(() => {
    void commands.getAppSettings().then((settings) => {
      setEnabled(settings.update_databases_on_start);
    });
  }, []);

  const save = async (next: boolean) => {
    const result = await commands.setUpdateDatabasesOnStart(next);
    if (result.status === "ok") setEnabled(result.data.update_databases_on_start);
    else toast.error(describeError(result.error));
  };

  return { enabled, save };
}
