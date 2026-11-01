import { t } from "i18next";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { commands, type AvailableUpdates, type UpdateAllReport } from "@/bindings";
import { withoutBlacklisted } from "@/hooks/useBlacklistGuard";
import type { SteamCmdDownload } from "@/hooks/useSteamCmdDownload";
import { describeError } from "@/lib/messages";
import {
  followsSteamCmd,
  summaryOf,
  updateCount,
  withSteamCmdResult,
  type Titles,
  type UpdateSummary,
} from "@/lib/updateSummary";

const NONE: AvailableUpdates = { workshop: [], github: [], github_error: null };

/** Games whose mods were already looked at for updates since the app started. */
const checkedGames = new Set<string>();

/** Says what "update all" did: one toast for what got updated and one for each failure. */
function announce(summary: UpdateSummary, onRescan: () => void): void {
  const { updated, requested, failed } = summary;
  if (updated.length > 0)
    toast.success(t("updates.all.done", { count: updated.length, names: updated.join(", ") }));
  if (requested.length > 0)
    toast.success(t("updates.all.requested", { count: requested.length }), {
      action: { label: t("workshop.subscribe.rescan"), onClick: onRescan },
    });
  for (const { name, reason } of failed) toast.error(t("updates.all.failed", { name, reason }));
  if (updated.length + requested.length + failed.length === 0)
    toast.success(t("updates.dialog.upToDate"));
}

/** A SteamCMD download whose result completes the summary of "update all". */
type Following = { summary: UpdateSummary; titles: Titles };

/**
 * Looks for newer versions of the installed mods (GitHub releases and
 * Workshop items) and keeps the result for the dialog; updates all of them;
 * and, when the user asked for it in Settings, looks once per start.
 * `onChanged` scans the game again after mods were replaced.
 */
export function useModUpdates(
  gameId: string,
  loaded: boolean,
  steamcmd: SteamCmdDownload,
  onChanged: () => void,
) {
  const [checking, setChecking] = useState(false);
  const [updating, setUpdating] = useState(false);
  const [open, setOpen] = useState(false);
  const [available, setAvailable] = useState<AvailableUpdates>(NONE);
  const following = useRef<Following | null>(null);
  const changed = useRef(onChanged);
  useEffect(() => {
    changed.current = onChanged;
  });

  /** The updates found, or `null` (with a toast unless `quiet`) if they couldn't be asked. */
  const look = async (quiet: boolean): Promise<AvailableUpdates | null> => {
    const result = await commands.checkModUpdates(gameId);
    if (result.status === "error") {
      if (!quiet) toast.error(describeError(result.error));
      return null;
    }
    if (result.data.github_error && !quiet)
      toast.error(t("updates.githubFailed", { reason: result.data.github_error }));
    setAvailable(result.data);
    return result.data;
  };

  const check = async () => {
    setChecking(true);
    const found = await look(false);
    setChecking(false);
    if (found) setOpen(true);
  };

  useEffect(() => {
    if (!loaded || checkedGames.has(gameId)) return;
    checkedGames.add(gameId);
    void commands.getAppSettings().then(async (settings) => {
      if (!settings.check_mod_updates_on_start) return;
      const found = await look(true);
      const count = found ? updateCount(found) : 0;
      if (count === 0) return;
      toast(t("updates.startup.found", { count }), {
        action: { label: t("updates.startup.view"), onClick: () => setOpen(true) },
      });
    });
    // `look` only reads `gameId`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [gameId, loaded]);

  const finish = (report: UpdateAllReport, titles: Titles) => {
    const summary = summaryOf(report, titles);
    if (report.github.updated.length > 0) changed.current();
    if (!followsSteamCmd(report)) {
      announce(summary, () => changed.current());
      return;
    }
    following.current = { summary, titles };
    steamcmd.follow(report.workshop.started.map((id) => ({ id, name: titles[id] ?? id })));
  };

  // A SteamCMD download that "update all" started ends with the last of its summary.
  const { status } = steamcmd;
  useEffect(() => {
    const waiting = following.current;
    if (!waiting || !status || status.phase === "Running") return;
    following.current = null;
    const unfinished = t("updates.all.unfinished");
    announce(withSteamCmdResult(waiting.summary, status, waiting.titles, unfinished), () =>
      changed.current(),
    );
  }, [status]);

  /** Updates what `found` lists; false if the user cancelled before anything was done. */
  const updateAll = async (found: AvailableUpdates = available): Promise<boolean> => {
    const asked = found.workshop.map((update) => update.remote_id);
    const allowed = asked.length > 0 ? await withoutBlacklisted(gameId, asked) : [];
    if (allowed === null) return false;
    const titles = Object.fromEntries(found.workshop.map((u) => [u.remote_id, u.title]));
    setUpdating(true);
    const progress = toast.loading(t("updates.all.progress"));
    const github = found.github.map((update) => update.mod_id);
    const result = await commands.updateAllMods(gameId, github, allowed);
    toast.dismiss(progress);
    setUpdating(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return false;
    }
    setAvailable(NONE);
    finish(result.data, titles);
    return true;
  };

  /** Looks for updates and installs every one found, without listing them first. */
  const checkAndUpdate = async () => {
    setChecking(true);
    const found = await look(false);
    setChecking(false);
    if (!found) return;
    if (updateCount(found) === 0) toast.success(t("updates.dialog.upToDate"));
    else await updateAll(found);
  };

  const openPage = async (modId: string) => {
    const result = await commands.openUpdatePage(gameId, modId);
    if (result.status === "error") toast.error(describeError(result.error));
  };

  return {
    checking,
    updating,
    open,
    setOpen,
    updates: available.workshop,
    githubUpdates: available.github,
    check,
    checkAndUpdate,
    updateAll,
    openPage,
  };
}

/** The "check for mod updates on startup" option in Settings. */
export function useCheckModUpdatesOnStart() {
  const [enabled, setEnabled] = useState(false);

  useEffect(() => {
    void commands.getAppSettings().then((settings) => {
      setEnabled(settings.check_mod_updates_on_start);
    });
  }, []);

  const save = async (next: boolean) => {
    const result = await commands.setCheckModUpdatesOnStart(next);
    if (result.status === "ok") setEnabled(result.data.check_mod_updates_on_start);
    else toast.error(describeError(result.error));
  };

  return { enabled, save };
}
