import { t } from "i18next";
import { useCallback, useEffect, useState, type Dispatch } from "react";
import { toast } from "sonner";

import { commands, type InstalledTranslations } from "@/bindings";
import { useCatalogVersion } from "@/hooks/useCatalog";
import { describeError } from "@/lib/messages";
import { catalogNeeded, pairsToAdd } from "@/lib/translations";
import { loadTranslationStatus, saveTranslationStatus } from "@/lib/translationPreference";
import type { ScanResult } from "@/lib/types";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

/**
 * The "Show translation status" option (remembered per viewer) and, while it
 * is on, the installed translations. `found` is `null` until known.
 */
export function useTranslationStatus(gameId: string, scan: ScanResult) {
  const [shown, setShown] = useState(loadTranslationStatus);
  const [found, setFound] = useState<InstalledTranslations | null>(null);
  const catalogVersion = useCatalogVersion();

  useEffect(() => {
    if (!shown) return;
    let cancelled = false;
    void commands.installedTranslations(gameId).then((result) => {
      if (cancelled) return;
      if (result.status === "ok") setFound(result.data);
      else toast.error(describeError(result.error));
    });
    return () => {
      cancelled = true;
    };
  }, [gameId, shown, scan, catalogVersion]);

  const toggle = () => {
    saveTranslationStatus(!shown);
    setShown(!shown);
  };
  return { shown, found: shown ? found : null, toggle };
}

/** Activates the installed translations of the active mods, each right after its target. */
export function useAddTranslations(
  gameId: string,
  state: ReadyState,
  dispatch: Dispatch<ModListAction>,
) {
  return useCallback(async () => {
    const result = await commands.installedTranslations(gameId);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (result.data.state === "CatalogNeeded") {
      toast.error(catalogNeeded());
      return;
    }
    const pairs = pairsToAdd(state.active, (id) => id in state.mods, result.data.pairs);
    if (pairs.length > 0) dispatch({ type: "addTranslations", pairs });
    toast.success(
      pairs.length === 0
        ? t("workshop.translations.none")
        : t("workshop.translations.added", { count: pairs.length }),
    );
  }, [gameId, state.active, state.mods, dispatch]);
}
