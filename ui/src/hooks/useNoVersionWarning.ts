import { t } from "i18next";
import { useEffect, useState, useSyncExternalStore } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { DatabaseInfo } from "@/lib/types";

// Updating the list (in Settings) must refresh the version warnings shown elsewhere.
let version = 0;
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function listUpdated() {
  version += 1;
  listeners.forEach((listener) => listener());
}

/** Changes whenever the list is downloaded again, to validate the mods again. */
export function useNoVersionWarningVersion(): number {
  return useSyncExternalStore(subscribe, () => version);
}

/** When the No Version Warning list was downloaded, and a way to download it again. */
export function useNoVersionWarning(gameId: string) {
  const [info, setInfo] = useState<DatabaseInfo | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [updating, setUpdating] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void commands.noVersionWarningInfo(gameId).then((result) => {
      if (cancelled) return;
      if (result.status === "ok") setInfo(result.data);
      else toast.error(describeError(result.error));
      setLoaded(true);
    });
    return () => {
      cancelled = true;
    };
  }, [gameId]);

  const update = async () => {
    setUpdating(true);
    const result = await commands.updateNoVersionWarning(gameId);
    setUpdating(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    setInfo(result.data);
    toast.success(t("settings.databases.noVersionWarning.updated", { count: result.data.count }));
    listUpdated();
  };

  return { info, loaded, updating, update };
}
