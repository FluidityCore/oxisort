import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

/**
 * Asks before discarding unsaved changes: when the window is closed, and for
 * any action wrapped with `guard` (e.g. rescanning).
 */
export function useUnsavedGuard(dirty: boolean) {
  const [pending, setPending] = useState<(() => void) | null>(null);
  const dirtyRef = useRef(dirty);

  useEffect(() => {
    dirtyRef.current = dirty;
  }, [dirty]);

  useEffect(() => {
    const window = getCurrentWindow();
    const unlisten = window.onCloseRequested((event) => {
      if (!dirtyRef.current) return;
      event.preventDefault();
      setPending(() => () => void window.destroy());
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);

  /** Runs `action` now, or once the user confirms discarding their changes. */
  const guard = useCallback((action: () => void) => {
    if (dirtyRef.current) setPending(() => action);
    else action();
  }, []);

  const confirm = () => {
    pending?.();
    setPending(null);
  };

  return { asking: pending !== null, guard, confirm, cancel: () => setPending(null) };
}
