import { useEffect, useState } from "react";

import { commands } from "@/bindings";
import type { Issue } from "@/lib/types";

/**
 * Re-validates whenever the active list changes, or `revision` does (the
 * user's rules or ignored issues changed). `null` means not scanned.
 */
export function useIssues(gameId: string, active: string[] | null, revision = 0): Issue[] {
  const [issues, setIssues] = useState<Issue[]>([]);

  useEffect(() => {
    if (!active) return;
    let current = true;
    void commands.validateMods(gameId, active).then((result) => {
      if (current && result.status === "ok") setIssues(result.data);
    });
    return () => {
      current = false;
    };
    // `revision` is a dependency only to run this again.
  }, [gameId, active, revision]);

  return active ? issues : [];
}
