import { t } from "i18next";
import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { commands, type GithubMod, type UpdateReport } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ScanResult } from "@/lib/types";

/** What the release dialog is for: installing a repository's release, or changing a mod's. */
export type ReleaseTarget = { kind: "install"; repo: string } | { kind: "switch"; mod: GithubMod };

export type GithubMods = ReturnType<typeof useGithubMods>;

/** Games whose auto-updating mods were already updated since the app started. */
const autoUpdatedGames = new Set<string>();

function announce(report: UpdateReport, updated: (names: string) => string): void {
  if (report.updated.length > 0) toast.success(updated(report.updated.join(", ")));
  for (const { name, reason } of report.failed) {
    toast.error(t("github.failed", { name, reason }));
  }
}

/** The mods installed from GitHub releases: the panel, updates and the release dialog. */
export function useGithubMods(gameId: string, scan: ScanResult | null, onChanged: () => void) {
  const [mods, setMods] = useState<GithubMod[]>([]);
  const [newer, setNewer] = useState<Record<string, string>>({});
  const [panelOpen, setPanelOpen] = useState(false);
  const [target, setTarget] = useState<ReleaseTarget | null>(null);
  const [busy, setBusy] = useState(false);
  const changed = useRef(onChanged);
  useEffect(() => {
    changed.current = onChanged;
  });

  const refresh = useCallback(async () => {
    const result = await commands.githubMods(gameId);
    if (result.status === "ok") setMods(result.data);
  }, [gameId]);

  // The backend lists the mods of its last scan, so look again after each one.
  useEffect(() => {
    if (!scan) return;
    let current = true;
    void commands.githubMods(gameId).then((result) => {
      if (current && result.status === "ok") setMods(result.data);
    });
    return () => {
      current = false;
    };
  }, [gameId, scan]);

  // Mods that opted in are updated once per start, in the background.
  useEffect(() => {
    if (!scan || autoUpdatedGames.has(gameId)) return;
    autoUpdatedGames.add(gameId);
    void commands.githubAutoUpdate(gameId).then((result) => {
      if (result.status !== "ok") return;
      announce(result.data, (names) => t("github.autoUpdated", { names }));
      if (result.data.updated.length > 0) changed.current();
    });
  }, [gameId, scan]);

  /** Looks for newer releases; the tag of each mod that has one, by mod id. */
  const check = async (): Promise<Record<string, string>> => {
    setBusy(true);
    try {
      const result = await commands.githubCheckUpdates(gameId);
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return {};
      }
      const found = Object.fromEntries(result.data.map(({ mod_id, tag }) => [mod_id, tag]));
      setNewer(found);
      if (result.data.length === 0) toast.success(t("github.panel.upToDate"));
      return found;
    } finally {
      setBusy(false);
    }
  };

  const update = async (modIds: string[]) => {
    setBusy(true);
    try {
      const result = await commands.githubUpdateMods(gameId, modIds);
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return;
      }
      announce(result.data, (names) => t("github.updated", { names }));
      setNewer({});
      await refresh();
      changed.current();
    } finally {
      setBusy(false);
    }
  };

  const setAutoUpdate = async (modId: string, enabled: boolean) => {
    const result = await commands.githubSetAutoUpdate(gameId, modId, enabled);
    if (result.status === "error") toast.error(describeError(result.error));
    await refresh();
  };

  /** Installs or changes to the release; `true` once it is done. */
  const apply = async (current: ReleaseTarget, tag: string, asset: string, repo: string) => {
    const result =
      current.kind === "install"
        ? await commands.githubInstallRelease(gameId, repo, tag, asset)
        : await commands.githubSwitchRelease(gameId, current.mod.mod_id, tag, asset);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return false;
    }
    if (current.kind === "install") toast.success(t("github.installed", { name: result.data }));
    else toast.success(t("github.switched", { name: current.mod.name, tag }));
    setNewer({});
    await refresh();
    changed.current();
    return true;
  };

  return {
    mods,
    byId: Object.fromEntries(mods.map((found) => [found.mod_id, found])),
    newer,
    busy,
    panelOpen,
    setPanelOpen,
    target,
    setTarget,
    check,
    update,
    setAutoUpdate,
    apply,
  };
}
