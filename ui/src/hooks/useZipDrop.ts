import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useEffect, useRef, useState } from "react";

import { zipPaths } from "@/lib/portal";

/**
 * Hands the .zip files dropped on the window to `onDrop` (real paths, from Tauri's native
 * drag-drop event) and says whether files are being dragged over it. Does nothing when `enabled`
 * is false, or outside Tauri.
 */
export function useZipDrop(enabled: boolean, onDrop: (paths: string[]) => void): boolean {
  const [hovering, setHovering] = useState(false);
  const handler = useRef(onDrop);
  useEffect(() => {
    handler.current = onDrop;
  });
  useEffect(() => {
    if (!enabled) return;
    let current = true;
    let stop: (() => void) | undefined;
    try {
      void getCurrentWebview()
        .onDragDropEvent(({ payload }) => {
          if (payload.type === "enter" || payload.type === "over") setHovering(true);
          else setHovering(false);
          if (payload.type !== "drop") return;
          const zips = zipPaths(payload.paths);
          if (zips.length > 0) handler.current(zips);
        })
        .then((unlisten) => {
          if (current) stop = unlisten;
          else unlisten();
        })
        .catch(() => undefined);
    } catch {
      // Not running inside Tauri (the e2e browser): there is nothing to listen to.
    }
    return () => {
      current = false;
      stop?.();
      setHovering(false);
    };
  }, [enabled]);
  return enabled && hovering;
}
