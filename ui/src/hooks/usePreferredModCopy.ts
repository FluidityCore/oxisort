import { useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Keeps copy selection separate from the folders selected for deletion. */
export function usePreferredModCopy(gameId: string) {
  const [pending, setPending] = useState(false);
  const choose = async (modId: string, path: string) => {
    setPending(true);
    try {
      const result = await commands.chooseModCopy(gameId, modId, path);
      if (result.status === "error") toast.error(describeError(result.error));
    } finally {
      setPending(false);
    }
  };
  return { pending, choose };
}
