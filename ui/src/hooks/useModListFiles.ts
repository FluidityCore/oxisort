import type { Dispatch } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ModListAction } from "@/state/modListReducer";

/** Imports and exports the active list as a mod list file. */
export function useModListFiles(
  gameId: string,
  active: string[] | null,
  dispatch: Dispatch<ModListAction>,
  onShowMissing: () => void,
) {
  const importList = async () => {
    const result = await commands.importModList(gameId);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (!result.data) return;
    const { active: imported, missing } = result.data;
    dispatch({ type: "import", active: imported, missing });
    toast.success(`Imported ${imported.length} mods. Save to apply them to the game.`);
    if (missing.length > 0) {
      toast.warning(`${missing.length} mods in the list aren't installed: ${missing.join(", ")}`, {
        action: { label: "View", onClick: onShowMissing },
      });
    }
  };

  const exportList = async () => {
    if (!active) return;
    const result = await commands.exportModList(gameId, active);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (result.data) toast.success(`Exported ${active.length} mods to ${result.data}`);
  };

  return { importList, exportList };
}
