import { t } from "i18next";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands, type Preset, type ToddsStatus, type ToddsStatus_Serialize } from "@/bindings";
import type { PendingModAction } from "@/components/mods/ConfirmModsDialog";
import { describeError } from "@/lib/messages";

const POLL_MS = 500;

export type ToddsRun = ReturnType<typeof useToddsRun>;

/** The run's status once it is no longer running. */
async function untilDone(): Promise<ToddsStatus_Serialize> {
  for (;;) {
    const status = await commands.toddsStatus();
    if (status.phase !== "Running") return status;
    await new Promise((resolve) => setTimeout(resolve, POLL_MS));
  }
}

/** Why a finished run didn't succeed, or `null` if it did. */
function failureOf(status: ToddsStatus_Serialize): string | null {
  if (status.phase === "Cancelled") return t("textures.beforeLaunch.cancelled");
  return status.error;
}

/**
 * Optimizes the textures of mods with todds (or deletes the ones it made) and
 * follows the run while it goes. `activeIds` are the active mods, for the
 * actions on the whole list and `allIds` every scanned mod. Deleting asks first: `cleaning` is that question.
 * `supported` is false for games whose textures can't be optimized.
 */
export function useToddsRun(gameId: string, activeIds: string[], allIds: string[]) {
  const [open, setOpen] = useState(false);
  const [status, setStatus] = useState<ToddsStatus | null>(null);
  const [toClean, setToClean] = useState<string[]>([]);
  const [supported, setSupported] = useState(false);
  const running = status?.phase === "Running";

  useEffect(() => {
    let cancelled = false;
    void commands.gameInfo(gameId).then((result) => {
      if (!cancelled) setSupported(result.status === "ok" && result.data.textures);
    });
    return () => {
      cancelled = true;
    };
  }, [gameId]);

  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => {
      void commands.toddsStatus().then(setStatus);
    }, POLL_MS);
    return () => clearInterval(timer);
  }, [running]);

  /** Starts todds on these mods and opens its progress. Returns why it couldn't start, if so. */
  const begin = async (preset: Preset, ids: string[]): Promise<string | null> => {
    const result = await commands.startTodds(gameId, preset, ids);
    if (result.status === "error") return describeError(result.error);
    // Polling replaces this at once; it makes a run that ends before the first
    // poll still count as one that was running.
    setStatus({ phase: "Running", preset, dry_run: false, mods: ids.length, log: [], error: null });
    setOpen(true);
    return null;
  };

  /** [`begin`], with a toast saying why it couldn't start. */
  const start = async (preset: Preset, ids: string[]) => {
    const problem = await begin(preset, ids);
    if (problem !== null) toast.error(problem);
  };

  /**
   * Optimizes the active mods and waits for it, if the user asked for that
   * before launching. Returns why it failed, or `null` when the game can launch.
   */
  const beforeLaunch = async (): Promise<string | null> => {
    const info = await commands.toddsInfo();
    if (!supported || !info.settings.run_before_launch) return null;
    const problem = await begin("Optimize", activeIds);
    if (problem !== null) return problem;
    const done = await untilDone();
    setStatus(done);
    setOpen(false);
    return failureOf(done);
  };

  const cleaning: PendingModAction = {
    pending: toClean,
    confirm: async () => {
      const ids = toClean;
      setToClean([]);
      await start("Clean", ids);
    },
    cancel: () => setToClean([]),
  };

  return {
    supported,
    open,
    running,
    status,
    optimize: (ids: string[]) => void start("Optimize", ids),
    optimizeActive: () => void start("Optimize", activeIds),
    optimizeAll: () => void start("Optimize", allIds),
    beforeLaunch,
    clean: setToClean,
    cleanActive: () => setToClean(activeIds),
    cleaning,
    cancel: () => void commands.cancelTodds(),
    close: () => setOpen(false),
  };
}
