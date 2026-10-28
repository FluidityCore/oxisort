import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { Snapshot } from "@/lib/types";

/**
 * The saved mod lists, newest first, reloaded each time `open` becomes true,
 * and a way to change the note of one.
 */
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

  const saveNote = async (id: string, note: string) => {
    const result = await commands.setHistoryNote(gameId, id, note);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    const saved = note.trim();
    setSnapshots((all) => all && all.map((s) => (s.id === id ? { ...s, note: saved } : s)));
  };

  return { snapshots, saveNote };
}
