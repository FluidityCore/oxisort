import { useState, type Dispatch } from "react";
import { toast } from "sonner";
import { commands, type LinkedList_Serialize } from "@/bindings";
import { describeError } from "@/lib/messages";
import { noteChanges, resolveChanges, type NoteChange } from "@/lib/noteConflicts";
import type { NotesById } from "@/lib/types";
import type { ModListAction } from "@/state/modListReducer";

/** Stages the entire annotation import whenever at least one mod conflicts. */
export function useSharedNotes(gameId: string, dispatch: Dispatch<ModListAction>) {
  const [pending, setPending] = useState<NoteChange[] | null>(null);
  const [busy, setBusy] = useState(false);
  const save = async (notes: NotesById) => {
    setBusy(true);
    try {
      for (const [id, note] of Object.entries(notes)) {
        const result = await commands.saveModNote(gameId, id, note);
        if (result.status === "error") {
          toast.error(describeError(result.error));
          return;
        }
        dispatch({ type: "setNote", id, note: result.data });
      }
      setPending(null);
    } finally {
      setBusy(false);
    }
  };
  const stage = async (
    data: Pick<LinkedList_Serialize, "notes" | "conflicts">,
    mine: NotesById,
  ) => {
    const shared = { ...data.notes.mods };
    const before = { ...mine };
    for (const conflict of data.conflicts) {
      shared[conflict.id] = conflict.after;
      before[conflict.id] = conflict.before;
    }
    const changes = noteChanges(before, shared);
    if (changes.some((change) => change.conflict)) setPending(changes);
    else await save(resolveChanges(changes, "shared"));
  };
  return { pending, busy, stage, confirm: save, close: () => setPending(null) };
}

export type SharedNotes = ReturnType<typeof useSharedNotes>;
