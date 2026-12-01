import { t } from "i18next";
import { useEffect } from "react";
import { toast } from "sonner";

import { commands, type DownloadedMod } from "@/bindings";
import { outcomeOf, useLoaded } from "@/hooks/useLoaded";
import { installDroppedOnWindow } from "@/hooks/usePortalInstall";
import { DOWNLOADS_POLL_MS, freshOffers, watchSince } from "@/lib/downloadOffers";

/** Asks whether to install `found`; nothing is installed unless the user says so. */
function offer(gameId: string, found: DownloadedMod, onInstalled: () => void): void {
  toast(t("portal.offers.offer", { name: found.name, version: found.version }), {
    id: found.path,
    duration: Infinity,
    action: {
      label: t("portal.offers.install"),
      onClick: () => void installDroppedOnWindow(gameId, [found.path], onInstalled),
    },
    cancel: { label: t("portal.offers.ignore"), onClick: () => undefined },
  });
}

/** Looks at the Downloads folder every few seconds and offers each new mod zip; returns the stop. */
function watch(gameId: string, onInstalled: () => void): () => void {
  const since = watchSince(Date.now());
  const seen = new Set<string>();
  let stopped = false;
  const poll = async () => {
    const result = await commands.scanDownloads(gameId, since);
    if (stopped || result.status !== "ok") return;
    for (const found of freshOffers(result.data, seen)) {
      seen.add(found.path);
      offer(gameId, found, onInstalled);
    }
  };
  const timer = setInterval(() => void poll(), DOWNLOADS_POLL_MS);
  void poll();
  return () => {
    stopped = true;
    clearInterval(timer);
    seen.forEach((path) => toast.dismiss(path));
  };
}

/**
 * While the game has a mod portal and the user turned on "offer to install the mods that appear in
 * Downloads" (off by default), offers each new mod zip there. It stops when the setting is turned
 * off or the game changes. `settingsOpen` makes it read the setting again after Settings closes.
 */
export function useDownloadOffers(
  gameId: string,
  available: boolean,
  settingsOpen: boolean,
  onInstalled: () => void,
): void {
  const setting = useLoaded<boolean>(`${gameId}\u0000${settingsOpen}`, async () => {
    const result = await commands.getSettings(gameId);
    return outcomeOf(
      result.status === "ok"
        ? { status: "ok", data: result.data.offer_downloads }
        : { status: "error", error: result.error },
    );
  });
  const enabled = available && setting.outcome?.ok === true && setting.outcome.data;
  useEffect(() => {
    if (!enabled) return;
    return watch(gameId, onInstalled);
    // The watcher uses the callback current when it starts: `onInstalled` only rescans.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [gameId, enabled]);
}
