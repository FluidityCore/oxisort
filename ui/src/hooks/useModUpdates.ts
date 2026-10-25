import { useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ModUpdate } from "@/lib/types";

/** Checks which installed mods have a newer version and keeps the result for the dialog. */
export function useModUpdates(gameId: string) {
  const [checking, setChecking] = useState(false);
  const [open, setOpen] = useState(false);
  const [updates, setUpdates] = useState<ModUpdate[]>([]);

  const check = async () => {
    setChecking(true);
    const result = await commands.checkModUpdates(gameId);
    setChecking(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    setUpdates(result.data);
    setOpen(true);
  };

  const openPage = async (modId: string) => {
    const result = await commands.openUpdatePage(gameId, modId);
    if (result.status === "error") toast.error(describeError(result.error));
  };

  return { checking, open, setOpen, updates, check, openPage };
}
