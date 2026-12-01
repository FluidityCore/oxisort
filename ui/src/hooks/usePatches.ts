import { t } from "i18next";
import { useCallback, useEffect, useState } from "react";
import { toast } from "sonner";

import {
  commands,
  type PatchDraft_Serialize as PatchDraft,
  type PatchOverview_Serialize as PatchOverview,
  type PathCheck,
} from "@/bindings";
import { describeError } from "@/lib/messages";

type Result<T> =
  { status: "ok"; data: T } | { status: "error"; error: Parameters<typeof describeError>[0] };

/** The data of a command, or `null` after showing its error. */
function unwrap<T>(result: Result<T>): T | null {
  if (result.status === "ok") return result.data;
  toast.error(describeError(result.error));
  return null;
}

/** Whether a command that returns nothing succeeded, after showing its error if not. */
function succeeded(result: Result<null>): boolean {
  if (result.status === "ok") return true;
  toast.error(describeError(result.error));
  return false;
}

/**
 * The instance's patches over other mods and the actions on them. `onPatchModCreated` runs with
 * the patch mod's id the first time a patch creates it, so the list can activate it. Patches are
 * judged against the scanned mods, so they are first read once `scanned`.
 */
export function usePatches(
  gameId: string,
  scanned: boolean,
  onPatchModCreated: (id: string) => void,
) {
  const [overview, setOverview] = useState<PatchOverview | null>(null);

  const refresh = useCallback(async () => {
    const data = unwrap(await commands.patchOverview(gameId));
    if (data) setOverview(data);
    return data;
  }, [gameId]);

  useEffect(() => {
    if (!scanned) return;
    let current = true;
    void commands.patchOverview(gameId).then((result) => {
      const data = current ? unwrap(result) : null;
      if (data) setOverview(data);
    });
    return () => {
      current = false;
    };
  }, [gameId, scanned]);

  const save = async (draft: PatchDraft): Promise<string | null> => {
    const saved = unwrap(await commands.savePatch(gameId, draft));
    if (!saved) return null;
    toast.success(t("patches.saved", { title: saved.patch.title }));
    await refresh();
    if (saved.created) onPatchModCreated(saved.patchModId);
    return saved.patch.id;
  };

  const remove = async (id: string) => {
    if (!succeeded(await commands.deletePatch(gameId, id))) return;
    toast.success(t("patches.deleted"));
    await refresh();
  };

  const review = async (id: string) => {
    if (!succeeded(await commands.markPatchReviewed(gameId, id))) return;
    await refresh();
  };

  const read = async (id: string) => unwrap(await commands.readPatch(gameId, id));
  const defs = async (modId: string) => unwrap(await commands.listModDefs(gameId, modId)) ?? [];
  const def = async (modId: string, kind: string, name: string) =>
    unwrap(await commands.readModDef(gameId, modId, kind, name));
  const check = async (path: string, targets: string[]): Promise<PathCheck | null> =>
    unwrap(await commands.checkPatchPath(gameId, path, targets));

  return { overview, refresh, save, remove, review, read, defs, def, check };
}

export type Patches = ReturnType<typeof usePatches>;

/** How many patches need attention: their targets changed, or a path finds nothing. */
export function attentionCount(overview: PatchOverview | null): number {
  return (
    overview?.patches.filter((patch) => patch.state === "review" || patch.state === "broken")
      .length ?? 0
  );
}

/**
 * After each scan, refreshes the patches and, when some need attention (a targeted mod changed
 * or a path finds nothing), says so with a way to open the Patches tab.
 */
export function usePatchReviewNotice(patches: Patches, scan: unknown, onOpen: () => void) {
  const { refresh } = patches;
  useEffect(() => {
    if (!scan) return;
    void refresh().then((overview) => {
      const count = attentionCount(overview);
      if (count === 0) return;
      toast.warning(t("patches.notice", { count }), {
        id: "patch-review",
        action: { label: t("patches.openPatches"), onClick: onOpen },
      });
    });
    // The notice belongs to each new scan; `onOpen` is a fresh closure every render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scan, refresh]);
}
