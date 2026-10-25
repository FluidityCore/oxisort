import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { Snapshot } from "@/lib/types";

/** The saved mod lists, newest first, reloaded each time `open` becomes true. */
export function useHistory(gameId: string, open: boolean) {
  const [snapshots, setSnapshots] = useState<Snapshot[] | null>(null);

  useEffect(() => {
    if (!open) return;
    let current = true;
    void commands.listHistory(gameId).then((result) => {
      if (!current) return;
      if (result.status === "ok") setSnapshots(result.data);
      else toast.error(describeError(result.error));
    });
    return () => {
      current = false;
    };
  }, [gameId, open]);

  return snapshots;
}
