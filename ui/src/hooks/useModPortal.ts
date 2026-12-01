import { useState } from "react";

import { installDroppedOnWindow } from "@/hooks/usePortalInstall";
import { useZipDrop } from "@/hooks/useZipDrop";

/**
 * The game's mod portal as the mod list screen uses it: whether the dialog is open and, when the
 * game has a portal, the installation of the .zip files dropped on the window. While the dialog
 * is open it takes the drops itself, to match them with the mod it shows.
 */
export function useModPortal(gameId: string, available: boolean, onInstalled: () => void) {
  const [open, setOpen] = useState(false);
  const dropping = useZipDrop(available && !open, (paths) => {
    void installDroppedOnWindow(gameId, paths, onInstalled);
  });
  return { available, open, setOpen, dropping };
}
