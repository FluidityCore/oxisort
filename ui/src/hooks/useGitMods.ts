import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ScanResult } from "@/lib/types";

export function useGitMods(gameId: string, scan: ScanResult, onUpdated: () => void) {
  const [ids, setIds] = useState<string[]>([]);
  const [updating, setUpdating] = useState(false);
  useEffect(() => {
    void commands.gitBackedMods(gameId).then((result) => {
      if (result.status === "ok") setIds(result.data);
    });
  }, [gameId, scan]);
  const update = async (id: string) => {
    setUpdating(true);
    try {
      const result = await commands.updateGitMod(gameId, id);
      if (result.status === "error") toast.error(describeError(result.error));
      else {
        toast.success("Updated from Git");
        onUpdated();
      }
    } finally {
      setUpdating(false);
    }
  };
  return { ids, updating, update };
}
