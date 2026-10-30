import { useEffect, useRef } from "react";

/** Launch once the opened instance has scanned, through the usual confirmation flow. */
export function useLaunchOnReady(pending: boolean, ready: boolean, request: () => void) {
  const requested = useRef(false);
  useEffect(() => {
    if (!pending || !ready || requested.current) return;
    requested.current = true;
    request();
  }, [pending, ready, request]);
}
