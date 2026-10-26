import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands, type Preset, type ToddsStatus } from "@/bindings";
import type { PendingModAction } from "@/components/mods/ConfirmModsDialog";
import { describeError } from "@/lib/messages";

const POLL_MS = 500;

export type ToddsRun = ReturnType<typeof useToddsRun>;

/**
 * Optimizes the textures of mods with todds (or deletes the ones it made) and
 * follows the run while it goes. `activeIds` are the active mods, for the
 * actions on the whole list. Deleting asks first: `cleaning` is that question.
 * `supported` is false for games whose textures can't be optimized.
 */
export function useToddsRun(gameId: string, activeIds: string[]) {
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

  /** Starts todds on these mods and opens its progress; a toast says why it couldn't start. */
  const start = async (preset: Preset, ids: string[]) => {
    const result = await commands.startTodds(gameId, preset, ids);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    // Polling replaces this at once; it makes a run that ends before the first
    // poll still count as one that was running.
    setStatus({ phase: "Running", preset, dry_run: false, mods: ids.length, log: [], error: null });
    setOpen(true);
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
    clean: setToClean,
    cleanActive: () => setToClean(activeIds),
    cleaning,
    cancel: () => void commands.cancelTodds(),
    close: () => setOpen(false),
  };
}
