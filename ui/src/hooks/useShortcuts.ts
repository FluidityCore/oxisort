import { useEffect, useRef } from "react";

import { matchShortcut, type ShortcutId } from "@/lib/shortcuts";
import { overlayOpen } from "@/lib/listFocus";

/** What each shortcut does; one that is missing is disabled, and does nothing. */
export type ShortcutHandlers = Partial<Record<ShortcutId, () => void>>;

/** Runs the handler of the global shortcut pressed, unless a dialog or menu is open. */
export function useShortcuts(handlers: ShortcutHandlers): void {
  const latest = useRef(handlers);
  useEffect(() => {
    latest.current = handlers;
  });

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const id = matchShortcut(event);
      if (id === null || overlayOpen()) return;
      event.preventDefault();
      if (!event.repeat) latest.current[id]?.();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
}
