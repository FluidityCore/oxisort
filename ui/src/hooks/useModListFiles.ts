import type { Dispatch } from "react";
import { toast } from "sonner";

import { commands, type ImportedList, type SharedList } from "@/bindings";
import { describeError } from "@/lib/messages";
import { buildListReport } from "@/lib/modListReport";
import { appendable, listToSave } from "@/state/modListReducer";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

function warnMissing(missing: string[], onShowMissing: () => void) {
  if (missing.length === 0) return;
  toast.warning(`${missing.length} mods in the list aren't installed: ${missing.join(", ")}`, {
    action: { label: "View", onClick: onShowMissing },
  });
}

/** Imports, appends, exports and copies the active list as a mod list file or report. */
export function useModListFiles(
  gameId: string,
  ready: ReadyState | null,
  dispatch: Dispatch<ModListAction>,
  onShowMissing: () => void,
) {
  const applyImport = (data: ImportedList) => {
    dispatch({ type: "import", active: data.active, missing: data.missing });
    toast.success(`Imported ${data.active.length} mods. Save to apply them to the game.`);
    warnMissing(data.missing, onShowMissing);
  };

  const importList = async () => {
    const result = await commands.importModList(gameId);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (!result.data) return;
    applyImport(result.data);
  };

  const importLink = async (link: string): Promise<boolean> => {
    const trimmed = link.trim();
    const result = /^(\d+|https:\/\/steamcommunity\.com\/)/i.test(trimmed)
      ? await commands.importWorkshopCollection(gameId, trimmed)
      : await commands.importRentryList(gameId, trimmed);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return false;
    }
    applyImport(result.data);
    return true;
  };

  const shareRentry = async (): Promise<SharedList | null> => {
    if (!ready) return null;
    const report = buildListReport(ready.active, ready.missing, ready.mods);
    const result = await commands.shareRentryList(report);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return null;
    }
    return result.data;
  };

  const appendList = async () => {
    if (!ready) return;
    const result = await commands.importModList(gameId);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (!result.data) return;
    const { active: imported, missing } = result.data;
    const added = appendable(ready, imported).length;
    dispatch({ type: "append", active: imported, missing });
    toast.success(`Appended ${added} mods. Save to apply them to the game.`);
    warnMissing(missing, onShowMissing);
  };

  const exportList = async () => {
    if (!ready) return;
    const result = await commands.exportModList(gameId, ready.active);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (result.data) toast.success(`Exported ${ready.active.length} mods to ${result.data}`);
  };

  const copyList = async () => {
    if (!ready) return;
    const report = buildListReport(ready.active, ready.missing, ready.mods);
    try {
      await navigator.clipboard.writeText(report);
      toast.success(`Copied ${listToSave(ready).length} mods to the clipboard`);
    } catch {
      toast.error("Couldn't copy to the clipboard");
    }
  };

  return { importList, importLink, shareRentry, appendList, exportList, copyList };
}
