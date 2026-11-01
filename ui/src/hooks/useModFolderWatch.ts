import { Channel } from "@tauri-apps/api/core";
import { useEffect, useRef, useSyncExternalStore } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type ModWatchEvent, type ScanResult } from "@/bindings";
import { describeError } from "@/lib/messages";

// The setting is read once and shared, so the Settings dialog and the mod
// manager see the same value without the manager remounting.
let enabled = false;
let requested = false;
const listeners = new Set<() => void>();

function publish(next: boolean): void {
  enabled = next;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  if (!requested) {
    requested = true;
    void commands.getAppSettings().then((settings) => publish(settings.watch_mod_folders));
  }
  return () => void listeners.delete(listener);
}

/** Whether to scan again when the mod folders change, and how to turn that on or off. */
export function useWatchModFoldersSetting() {
  const watching = useSyncExternalStore(subscribe, () => enabled);

  const setWatching = async (next: boolean) => {
    const result = await commands.setWatchModFolders(next);
    if (result.status === "ok") publish(result.data.watch_mod_folders);
    else toast.error(t("settings.watchFolders.failed", { message: describeError(result.error) }));
  };

  return { watching, setWatching };
}

/** Includes the excluded config folder so path changes rebuild the watch targets. */
export function modRootsKey(scan: ScanResult | null): string | null {
  return scan
    ? JSON.stringify([scan.paths.mod_roots.map((root) => root.path), scan.paths.config_dir])
    : null;
}

/**
 * While the setting is on and the game is scanned, watches its mod folders
 * and calls `onChange` after each burst of changes. The watch restarts when
 * the game, its instance or its mod folders change (`rootsKey`), and stops
 * when the setting is turned off or on unmount.
 */
export function useModFolderWatch(
  gameId: string,
  rootsKey: string | null,
  onChange: () => void,
): void {
  const { watching } = useWatchModFoldersSetting();
  // The latest callback, so the watch is not restarted every time it changes.
  const handler = useRef(onChange);
  useEffect(() => {
    handler.current = onChange;
  });

  useEffect(() => {
    if (!watching || rootsKey === null) return;
    const watchId = crypto.randomUUID();
    const channel = new Channel<ModWatchEvent>();
    channel.onmessage = (event) => {
      if (event.kind === "Changed") handler.current();
      else toast.error(t("settings.watchFolders.failed", { message: event.message }));
    };
    void commands.startModWatch(gameId, watchId, channel).then((result) => {
      if (result.status === "error") {
        toast.error(t("settings.watchFolders.failed", { message: describeError(result.error) }));
      }
    });
    return () => void commands.stopModWatch(watchId);
  }, [gameId, rootsKey, watching]);
}

type Change = {
  /** A scan is already running, and will see the change. */
  loading: boolean;
  unsaved: boolean;
  /** Scans now. */
  scan: () => void;
  /** Scans after confirming that unsaved changes may be discarded. */
  rescan: () => void;
};

/** Scans again, or, if that would drop unsaved changes, leaves the choice to the user. */
export function foldersChanged({ loading, unsaved, scan, rescan }: Change): void {
  if (loading) return;
  if (!unsaved) {
    scan();
    return;
  }
  toast(t("settings.watchFolders.changed"), {
    id: "mod-folders-changed",
    action: { label: t("settings.watchFolders.rescan"), onClick: rescan },
  });
}
