import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { commands, type DownloadStatus } from "@/bindings";
import { withoutBlacklisted } from "@/hooks/useBlacklistGuard";
import { describeError } from "@/lib/messages";

const POLL_MS = 500;

/** A Workshop item to download, with the name to show for it. */
export type WorkshopDownload = { id: string; name: string };

export type SteamCmdDownload = ReturnType<typeof useSteamCmdDownload>;

/** Starts a download of these Workshop ids in the background. */
type Begin = (ids: string[]) => ReturnType<typeof commands.startSteamcmdDownload>;

/**
 * Downloads Workshop mods with SteamCMD and follows the download while it runs.
 * `onDownloaded` is called once a download that got at least one mod finishes,
 * so the caller can scan the game again. `supported` is false for games that
 * aren't on Steam.
 */
export function useSteamCmdDownload(gameId: string, onDownloaded: () => void) {
  const [open, setOpen] = useState(false);
  const [status, setStatus] = useState<DownloadStatus | null>(null);
  const [names, setNames] = useState<Record<string, string>>({});
  const [supported, setSupported] = useState(false);
  const running = status?.phase === "Running";

  useEffect(() => {
    let cancelled = false;
    void commands.gameInfo(gameId).then((result) => {
      if (!cancelled) setSupported(result.status === "ok" && result.data.steam);
    });
    return () => {
      cancelled = true;
    };
  }, [gameId]);

  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => {
      void commands.steamcmdDownloadStatus().then(setStatus);
    }, POLL_MS);
    return () => clearInterval(timer);
  }, [running]);

  useRescanWhenDone(status, onDownloaded);

  /** Opens the progress of a download that was just started for `items`. */
  const follow = (items: WorkshopDownload[]) => {
    setNames(Object.fromEntries(items.map((item) => [item.id, item.name])));
    // Polling replaces this at once; it makes a download that ends before the
    // first poll still count as one that was running.
    setStatus({
      phase: "Running",
      items: items.map((item) => ({ id: item.id, state: "Pending", detail: null })),
      log: [],
      error: null,
    });
    setOpen(true);
  };

  /**
   * Starts the download and opens its progress; false (with a toast) if it couldn't start.
   * `begin` starts it with the ids that may be downloaded, for actions that do more than download.
   */
  const start = async (
    asked: WorkshopDownload[],
    begin: Begin = (ids) => commands.startSteamcmdDownload(gameId, ids),
  ): Promise<boolean> => {
    const allowed = await withoutBlacklisted(
      gameId,
      asked.map((item) => item.id),
    );
    if (allowed === null) return false;
    const items = asked.filter((item) => allowed.includes(item.id));
    const result = await begin(allowed);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return false;
    }
    follow(items);
    return true;
  };

  const cancel = () => void commands.cancelSteamcmdDownload();
  const close = () => setOpen(false);

  return { supported, open, running, status, names, start, follow, cancel, close };
}

/** Calls `onDownloaded` when a running download ends having downloaded something. */
function useRescanWhenDone(status: DownloadStatus | null, onDownloaded: () => void) {
  const before = useRef<DownloadStatus["phase"] | null>(null);
  useEffect(() => {
    const phase = status?.phase ?? null;
    const ended = before.current === "Running" && phase !== null && phase !== "Running";
    before.current = phase;
    if (ended && status?.items.some((item) => item.state === "Downloaded")) onDownloaded();
  }, [status, onDownloaded]);
}
