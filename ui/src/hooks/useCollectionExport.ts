import { useEffect, useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import type { CollectionDetails, Selection } from "@/bindings";
import { describeError } from "@/lib/messages";

const EMPTY: CollectionDetails = {
  title: "",
  description: "",
  visibility: "private",
  collection_id: null,
};

export function useCollectionExport(gameId: string, activeIds: string[], onDone: () => void) {
  // Keep the list the user reviewed, even if a background scan finishes while the dialog is open.
  const [ids] = useState(activeIds);
  const draft = useCollectionDraft(gameId, ids);
  const { details, savedId, setSavedId } = draft;
  const [update, setUpdate] = useState(true);
  const [busy, setBusy] = useState(false);
  const submit = async () => {
    setBusy(true);
    try {
      const id = await publish(
        gameId,
        ids,
        { ...details, collection_id: update ? savedId : null },
        onDone,
      );
      if (id) {
        setSavedId(id);
        setUpdate(true);
      }
    } finally {
      setBusy(false);
    }
  };
  return { ...draft, update, setUpdate, busy, submit };
}

function useCollectionDraft(gameId: string, activeIds: string[]) {
  const [details, setDetails] = useState<CollectionDetails>(EMPTY);
  const [selection, setSelection] = useState<Selection | null>(null);
  const [savedId, setSavedId] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    void Promise.all([
      commands.collectionSelection(gameId, activeIds),
      commands.savedWorkshopCollection(gameId),
    ]).then(([selected, saved]) => {
      if (cancelled) return;
      if (selected.status === "ok") setSelection(selected.data);
      else toast.error(describeError(selected.error));
      if (saved.status === "ok" && saved.data) {
        setDetails(saved.data);
        setSavedId(saved.data.collection_id);
      } else if (saved.status === "error") toast.error(describeError(saved.error));
    });
    return () => {
      cancelled = true;
    };
  }, [gameId, activeIds]);
  return { details, setDetails, selection, savedId, setSavedId };
}

async function publish(
  gameId: string,
  ids: string[],
  details: CollectionDetails,
  onDone: () => void,
) {
  const result = await commands.exportWorkshopCollection(gameId, ids, details);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return null;
  }
  const { collection_id, error, needs_legal_agreement } = result.data;
  if (needs_legal_agreement) toast.info(t("workshop.export.legal"));
  if (error) {
    toast.error(t("workshop.export.failed", { id: collection_id, reason: error }));
    if (needs_legal_agreement) await openCollection(gameId, collection_id);
    return collection_id;
  }
  toast.success(t("workshop.export.done"));
  await openCollection(gameId, collection_id);
  onDone();
  return collection_id;
}

async function openCollection(gameId: string, id: string) {
  const opened = await commands.openWorkshopItem(gameId, id);
  if (opened.status === "error") toast.error(describeError(opened.error));
}

export type CollectionExport = ReturnType<typeof useCollectionExport>;
