import { t } from "i18next";
import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";

import { commands, type DownloadEntry } from "@/bindings";
import { subscribeItems } from "@/hooks/useWorkshopSubscribe";
import type { SteamCmdDownload } from "@/hooks/useSteamCmdDownload";
import { describeError } from "@/lib/messages";

/** Sent by the Workshop browser window when the user presses one of its Add buttons. */
type AddRequest = { game_id: string; item_id: string; only_missing: boolean };

/** Event name of [`AddRequest`], kept in sync with `workshop_browser.rs`. */
const ADD_EVENT = "workshop-add";

export type WorkshopDownloads = ReturnType<typeof useWorkshopDownloads>;

/**
 * The download list of the Workshop browser: items the user adds from the
 * browser window (which asks through [`ADD_EVENT`]) or by id, and then
 * downloads with Steam or SteamCMD. The list itself lives in the backend, per
 * game, so it outlasts the window.
 */
export function useWorkshopDownloads(
  gameId: string,
  steamcmd: SteamCmdDownload,
  onRescan: () => void,
) {
  const [open, setOpen] = useState(false);
  const [entries, setEntries] = useState<DownloadEntry[]>([]);
  const fromList = useRef(false);

  // Bumped to read the list again; it is also read whenever the dialog opens.
  const [reload, setReload] = useState(0);
  const refresh = useCallback(() => setReload((count) => count + 1), []);

  useEffect(() => {
    let cancelled = false;
    void commands.workshopDownloadList(gameId).then((result) => {
      if (!cancelled) setEntries(result.status === "ok" ? result.data : []);
    });
    return () => {
      cancelled = true;
    };
  }, [gameId, open, reload]);

  /** Adds an item id or Workshop URL (a collection adds its items) to `target`'s list. */
  const add = useCallback(
    async (target: string, input: string, onlyMissing: boolean): Promise<boolean> => {
      const result = await commands.addToDownloadList(target, input, onlyMissing);
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return false;
      }
      const { added, already_listed, installed } = result.data;
      if (added > 0) toast.success(t("workshop.downloads.added", { count: added }));
      else toast.info(t("workshop.downloads.nothingNew", { listed: already_listed, installed }));
      if (target === gameId) refresh();
      return true;
    },
    [gameId, refresh],
  );

  useEffect(() => {
    const listening = listen<AddRequest>(
      ADD_EVENT,
      ({ payload }) => void add(payload.game_id, payload.item_id, payload.only_missing),
    );
    return () => void listening.then((stop) => stop());
  }, [add]);

  const remove = useCallback(
    async (ids: string[]) => {
      const result = await commands.removeFromDownloadList(gameId, ids);
      if (result.status === "error") toast.error(describeError(result.error));
      refresh();
    },
    [gameId, refresh],
  );

  const clear = async () => {
    const result = await commands.clearDownloadList(gameId);
    if (result.status === "error") toast.error(describeError(result.error));
    refresh();
  };

  /** Subscribes to every listed item through Steam; the ones it took leave the list. */
  const downloadWithSteam = async () => {
    const subscribed = await subscribeItems(
      gameId,
      entries.map((entry) => entry.id),
      onRescan,
    );
    if (subscribed.length > 0) await remove(subscribed);
  };

  /** Downloads every listed item with SteamCMD; the ones it got leave the list when it ends. */
  const downloadWithSteamCmd = async () => {
    fromList.current = true;
    const started = await steamcmd.start(
      entries.map((entry) => ({ id: entry.id, name: entry.name || entry.id })),
    );
    if (started) setOpen(false);
    else fromList.current = false;
  };

  const { status } = steamcmd;
  useEffect(() => {
    if (!fromList.current || !status || status.phase === "Running") return;
    fromList.current = false;
    const done = status.items.filter((item) => item.state === "Downloaded");
    if (done.length > 0)
      void commands
        .removeFromDownloadList(
          gameId,
          done.map((item) => item.id),
        )
        .then(refresh);
  }, [gameId, status, refresh]);

  return {
    open,
    setOpen,
    entries,
    steamcmdSupported: steamcmd.supported,
    add: (input: string, onlyMissing: boolean) => add(gameId, input, onlyMissing),
    remove,
    clear,
    downloadWithSteam,
    downloadWithSteamCmd,
  };
}
