import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { duplicateGroups, visibleUnreadable } from "@/lib/integrity";
import { describeError } from "@/lib/messages";
import type { ReadyState } from "@/state/modListReducer";

/** The two panels for mods that need fixing by hand. */
export type IntegrityPanel = "duplicates" | "unreadable";

export type Integrity = ReturnType<typeof useIntegrity>;

/**
 * Duplicate mods and unreadable mod folders (minus the ones the user ignores),
 * and which panel is open. After each scan the first panel with something in it
 * opens by itself if the game's settings ask for that.
 */
export function useIntegrity(gameId: string, ready: ReadyState | null) {
  const [open, setOpen] = useState<IntegrityPanel | null>(null);
  const [ignored, setIgnored] = useState<string[]>([]);
  const scan = ready?.scan;
  const copies = ready?.copies;

  useEffect(() => {
    if (!scan || !copies) return;
    let current = true;
    void commands.getSettings(gameId).then((result) => {
      if (!current || result.status === "error") return;
      const { ignored_unreadable, review_integrity_after_scan } = result.data;
      setIgnored(ignored_unreadable);
      if (!review_integrity_after_scan) return;
      if (Object.keys(copies).length > 0) setOpen("duplicates");
      else if (visibleUnreadable(scan.report.issues, ignored_unreadable).length > 0)
        setOpen("unreadable");
    });
    return () => {
      current = false;
    };
  }, [gameId, scan, copies]);

  const saveIgnored = async (paths: string[]) => {
    const result = await commands.setIgnoredUnreadable(gameId, paths);
    if (result.status === "error") toast.error(describeError(result.error));
    else setIgnored(result.data.ignored_unreadable);
  };

  return {
    open,
    setOpen,
    ignored,
    duplicates: duplicateGroups(copies ?? {}),
    unreadable: visibleUnreadable(scan?.report.issues ?? [], ignored),
    ignore: (paths: string[]) => saveIgnored([...new Set([...ignored, ...paths])]),
    showIgnored: () => saveIgnored([]),
  };
}
