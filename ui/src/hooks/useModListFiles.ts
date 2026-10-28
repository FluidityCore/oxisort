import type { Dispatch } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type ImportedList, type SharedList } from "@/bindings";
import { describeError } from "@/lib/messages";
import { buildListReport } from "@/lib/modListReport";
import { appendable, listToSave } from "@/state/modListReducer";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

function warnMissing(missing: string[], onShowMissing: () => void) {
  if (missing.length === 0) return;
  toast.warning(t("app.listFiles.missing", { count: missing.length, names: missing.join(", ") }), {
    action: { label: t("app.listFiles.view"), onClick: onShowMissing },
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
    toast.success(t("app.listFiles.imported", { count: data.active.length }));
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

  const importSave = async () => {
    const result = await commands.importSaveList(gameId);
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
    toast.success(t("app.listFiles.appended", { count: added }));
    warnMissing(missing, onShowMissing);
  };

  const exportList = async () => {
    if (!ready) return;
    const result = await commands.exportModList(gameId, ready.active);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (result.data) {
      toast.success(t("app.listFiles.exported", { count: ready.active.length, path: result.data }));
    }
  };

  const copyList = async () => {
    if (!ready) return;
    const report = buildListReport(ready.active, ready.missing, ready.mods);
    try {
      await navigator.clipboard.writeText(report);
      toast.success(t("app.listFiles.copied", { count: listToSave(ready).length }));
    } catch {
      toast.error(t("app.clipboard.failed"));
    }
  };

  return { importList, importSave, importLink, shareRentry, appendList, exportList, copyList };
}
