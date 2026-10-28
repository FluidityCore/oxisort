import { t } from "i18next";
import { useCallback, useEffect, useState, useSyncExternalStore } from "react";
import { toast } from "sonner";

import { commands, type CatalogStatus } from "@/bindings";
import type { CatalogEntries } from "@/lib/catalog";
import { describeError } from "@/lib/messages";

// Updating the catalog (in Settings) must refresh the names shown elsewhere.
let version = 0;
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function catalogUpdated() {
  version += 1;
  listeners.forEach((listener) => listener());
}

/** Changes whenever the catalog is downloaded again, for what is derived from it. */
export function useCatalogVersion(): number {
  return useSyncExternalStore(subscribe, () => version);
}

/** Age and size of the downloaded Workshop database, and a way to download it again. */
export function useCatalogUpdate(gameId: string) {
  const [status, setStatus] = useState<CatalogStatus | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [updating, setUpdating] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void commands.catalogStatus(gameId).then((result) => {
      if (cancelled) return;
      if (result.status === "ok") setStatus(result.data);
      else toast.error(describeError(result.error));
      setLoaded(true);
    });
    return () => {
      cancelled = true;
    };
  }, [gameId]);

  const update = async () => {
    setUpdating(true);
    const result = await commands.updateCatalog(gameId);
    setUpdating(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    setStatus(result.data);
    toast.success(t("workshop.catalog.updated", { count: result.data.mod_count }));
    catalogUpdated();
  };

  return { status, loaded, updating, update };
}

/** The catalog's name and Workshop id for each of `ids` it knows. Empty without a catalog. */
export function useCatalogEntries(gameId: string, ids: string[]): CatalogEntries {
  const [entries, setEntries] = useState<CatalogEntries>({});
  const current = useSyncExternalStore(subscribe, () => version);
  const key = ids.join("\n");

  useEffect(() => {
    if (key === "") return;
    let cancelled = false;
    void commands.catalogEntries(gameId, key.split("\n")).then((result) => {
      if (cancelled) return;
      const found = result.status === "ok" ? result.data : [];
      setEntries(Object.fromEntries(found.map((entry) => [entry.mod_id, entry])));
    });
    return () => {
      cancelled = true;
    };
  }, [gameId, key, current]);

  return key === "" ? {} : entries;
}

/** Opens the Workshop page of the mod with this id. */
export function useOpenCatalogPage(gameId: string) {
  return useCallback(
    async (modId: string) => {
      const result = await commands.openCatalogPage(gameId, modId);
      if (result.status === "error") toast.error(describeError(result.error));
    },
    [gameId],
  );
}
