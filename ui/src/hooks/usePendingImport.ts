import { useEffect, useRef } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type PendingImport_Serialize } from "@/bindings";
import type { SharedNotes } from "@/hooks/useSharedNotes";
import { reportPatchImport } from "@/lib/patchImport";
import type { NotesById } from "@/lib/types";
import type { ReadyState } from "@/state/modListReducer";

type Review = {
  notes: SharedNotes;
  onShowMissing: () => void;
  onSort: () => void;
};

type Latest = { mine: NotesById; review: Review };

/**
 * When an instance made from a list is first opened, reviews the notes that came
 * with it and offers to fetch the mods it lacks and to sort the list.
 */
export function usePendingImport(gameId: string, ready: ReadyState | null, review: Review) {
  const isReady = ready !== null;
  // A toast's actions outlive the render that created it.
  const latest = useRef<Latest>({ mine: ready?.notes ?? {}, review });
  useEffect(() => {
    latest.current = { mine: ready?.notes ?? {}, review };
  });
  useEffect(() => {
    if (!isReady) return;
    void commands.takePendingImport(gameId).then((result) => {
      if (result.status === "ok" && result.data) void offer(result.data, latest);
    });
  }, [gameId, isReady]);
}

async function offer(data: PendingImport_Serialize, latest: { current: Latest }) {
  await latest.current.review.notes.stage(data, latest.current.mine);
  const { missing_count: missing } = data;
  reportPatchImport(data.patch_import);
  toast.info(t("instances.fromList.imported", { active: data.active_count, missing }), {
    duration: 20000,
    action: { label: t("mods.toast.sortAction"), onClick: () => latest.current.review.onSort() },
    cancel:
      missing > 0
        ? {
            label: t("instances.fromList.missing"),
            onClick: () => latest.current.review.onShowMissing(),
          }
        : undefined,
  });
}
