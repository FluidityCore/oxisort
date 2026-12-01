import { useState } from "react";

import type { PortalTab } from "@/hooks/usePortalDialog";
import { installDroppedOnWindow } from "@/hooks/usePortalInstall";
import { useZipDrop } from "@/hooks/useZipDrop";

/**
 * The game's mod portal as the mod list screen uses it: the tab its dialog is open on (`null`
 * when closed) and, when the game has a portal, the installation of the .zip files dropped on
 * the window. While the dialog is open it takes the drops itself, to match them with the zips
 * it is waiting for.
 */
export function useModPortal(gameId: string, available: boolean, onInstalled: () => void) {
  const [tab, setTab] = useState<PortalTab | null>(null);
  const dropping = useZipDrop(available && tab === null, (paths) => {
    void installDroppedOnWindow(gameId, paths, onInstalled);
  });
  return { available, tab, show: setTab, dropping };
}
