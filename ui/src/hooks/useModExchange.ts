import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";
import {
  commands,
  type ContextFormat,
  type PendingNotes_Serialize as PendingNotes,
} from "@/bindings";
import type { ModNote } from "@/lib/types";
import { describeError } from "@/lib/messages";

export type ModExchangeProps = {
  gameId: string;
  active: string[];
  onNoteApplied: (id: string, note: ModNote) => void;
};

/** File operations and the explicit confirmation boundary for imported notes. */
export function useModExchange(props: ModExchangeProps) {
  const [pending, setPending] = useState<PendingNotes | null>(null);
  const [busy, setBusy] = useState(false);
  const run = async (action: () => Promise<void>) => {
    setBusy(true);
    try {
      await action();
    } finally {
      setBusy(false);
    }
  };
  const preview = () =>
    run(async () => {
      const result = await commands.previewModNotes(props.gameId);
      if (result.status === "error") toast.error(describeError(result.error));
      else setPending(result.data);
    });
  const apply = () =>
    run(async () => {
      if (!pending) return;
      const result = await commands.applyModNotes(props.gameId, pending);
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return;
      }
      for (const change of pending.preview.changes) props.onNoteApplied(change.id, change.after);
      setPending(null);
      toast.success(t("toolbar.exchange.applied"));
    });
  const exportContext = (format: ContextFormat) => run(() => saveContext(props, format));
  return { pending, busy, preview, apply, exportContext, close: () => setPending(null) };
}

async function saveContext(props: ModExchangeProps, format: ContextFormat): Promise<void> {
  const result = await commands.exportModContext(props.gameId, props.active, format);
  if (result.status === "error") toast.error(describeError(result.error));
  else if (result.data) toast.success(t("toolbar.exchange.exported", { path: result.data }));
}

export type ModExchange = ReturnType<typeof useModExchange>;
