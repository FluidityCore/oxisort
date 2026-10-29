import { useEffect } from "react";

import { followSystemTheme } from "@/lib/appearance";

/** Keeps the app in step with the OS color scheme while the theme is set to follow it. */
export function useSystemTheme() {
  useEffect(() => followSystemTheme(), []);
}
