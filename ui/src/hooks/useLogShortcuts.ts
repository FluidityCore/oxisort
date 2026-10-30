import { useEffect } from "react";

import type { useLogView } from "@/hooks/useLogView";
import { isTypingTarget, overlayOpen } from "@/lib/listFocus";

export function useLogShortcuts(view: ReturnType<typeof useLogView>, onGoToLine: () => void) {
  useEffect(() => {
    const keydown = (event: KeyboardEvent) => {
      if (event.repeat || overlayOpen() || event.altKey) return;
      const command = event.ctrlKey || event.metaKey;
      if (command && event.key.toLowerCase() === "g") {
        event.preventDefault();
        onGoToLine();
      } else if (!command && event.key === "F2") {
        event.preventDefault();
        view.stepBookmark(event.shiftKey ? -1 : 1);
      } else if (command && event.key.toLowerCase() === "b" && !isTypingTarget(event.target)) {
        event.preventDefault();
        if (view.currentEntryId !== null) view.bookmarks.toggle(view.currentEntryId);
      }
    };
    window.addEventListener("keydown", keydown);
    return () => window.removeEventListener("keydown", keydown);
  }, [view, onGoToLine]);
}
