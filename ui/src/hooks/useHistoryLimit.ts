import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** How many saved lists the history keeps, loaded each time `open` becomes true. */
export function useHistoryLimit(gameId: string, open: boolean) {
  const [limit, setLimit] = useState<number | null>(null);

  useEffect(() => {
    if (!open) return;
    let current = true;
    void commands.getHistoryLimit(gameId).then((result) => {
      if (!current) return;
      if (result.status === "ok") setLimit(result.data);
      else toast.error(describeError(result.error));
    });
    return () => {
      current = false;
    };
  }, [gameId, open]);

  const change = async (next: number) => {
    const result = await commands.setHistoryLimit(gameId, next);
    if (result.status === "ok") setLimit(result.data);
    else toast.error(describeError(result.error));
  };

  return { limit, change };
}
