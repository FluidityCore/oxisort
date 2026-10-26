import { t } from "i18next";
import { useCallback, useEffect, useMemo, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ModReplacement, ReplacementsInfo, ScanResult } from "@/lib/types";

export type Replacements = {
  /** When the database was downloaded, or `null` if it never was. */
  info: ReplacementsInfo | null;
  /** Installed mods that have a replacement, in scan order. */
  list: ModReplacement[];
  /** The replacement of each listed mod, by mod id. */
  byMod: Record<string, ModReplacement>;
  updating: boolean;
  update: () => Promise<void>;
  openPage: (modId: string) => Promise<void>;
};

type Loaded = {
  info: Awaited<ReturnType<typeof commands.replacementsInfo>>;
  list: Awaited<ReturnType<typeof commands.listReplacements>>;
};

async function load(gameId: string): Promise<Loaded> {
  const [info, list] = await Promise.all([
    commands.replacementsInfo(gameId),
    commands.listReplacements(gameId),
  ]);
  return { info, list };
}

/** The "Use This Instead" database: its status, and which scanned mods it replaces. */
export function useReplacements(gameId: string, scan: ScanResult | null): Replacements {
  const [info, setInfo] = useState<ReplacementsInfo | null>(null);
  const [list, setList] = useState<ModReplacement[]>([]);
  const [updating, setUpdating] = useState(false);

  const apply = useCallback((loaded: Loaded) => {
    if (loaded.info.status === "ok") setInfo(loaded.info.data);
    if (loaded.list.status === "ok") setList(loaded.list.data);
  }, []);

  // The backend lists the mods of its last scan, so look again after each one.
  useEffect(() => {
    if (!scan) return;
    let current = true;
    void load(gameId).then((loaded) => {
      if (current) apply(loaded);
    });
    return () => {
      current = false;
    };
  }, [gameId, scan, apply]);

  const update = async () => {
    setUpdating(true);
    const result = await commands.updateReplacements(gameId);
    setUpdating(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    toast.success(t("replacements.updated", { count: result.data.count }));
    apply(await load(gameId));
  };

  const openPage = async (modId: string) => {
    const result = await commands.openReplacementPage(gameId, modId);
    if (result.status === "error") toast.error(describeError(result.error));
  };

  const byMod = useMemo(
    () => Object.fromEntries(list.map((entry) => [entry.mod_id, entry])),
    [list],
  );
  return { info, list, byMod, updating, update, openPage };
}
