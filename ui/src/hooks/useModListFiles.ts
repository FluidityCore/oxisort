import type { Dispatch } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type ImportedList, type PatchImport, type SharedList } from "@/bindings";
import { describeError } from "@/lib/messages";
import { reportPatchImport } from "@/lib/patchImport";
import { buildListReport } from "@/lib/modListReport";
import { useSharedNotes, type SharedNotes } from "@/hooks/useSharedNotes";
import { appendable, listToSave } from "@/state/modListReducer";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

function warnMissing(missing: string[], onShowMissing: () => void) {
  if (missing.length === 0) return;
  toast.warning(t("app.listFiles.missing", { count: missing.length, names: missing.join(", ") }), {
    action: { label: t("app.listFiles.view"), onClick: onShowMissing },
  });
}

type ListContext = {
  gameId: string;
  ready: ReadyState | null;
  dispatch: Dispatch<ModListAction>;
  onShowMissing: () => void;
  sharedNotes: SharedNotes;
};

/** Imports, appends, exports and copies the active list as a mod list file or report. */
export function useModListFiles(
  gameId: string,
  ready: ReadyState | null,
  dispatch: Dispatch<ModListAction>,
  onShowMissing: () => void,
) {
  const sharedNotes = useSharedNotes(gameId, dispatch);
  const context = { gameId, ready, dispatch, onShowMissing, sharedNotes };
  return {
    sharedNotes,
    importList: () => importFile(context, commands.importModList),
    importSave: () => importFile(context, commands.importSaveList),
    importOther: (path: string) =>
      importFile(context, (gameId) => commands.importOtherList(gameId, path)),
    importLink: (link: string) => importLink(context, link),
    shareRentry: () => shareRentry(context),
    shareAnnotated: (comments: boolean, patches: boolean) =>
      shareAnnotated(context, comments, patches),
    appendList: () => appendList(context),
    exportList: () => exportList(context),
    saveInto: (path: string) => saveInto(context, path),
    copyList: () => copyList(context),
  };
}

function applyImport({ dispatch, onShowMissing }: ListContext, data: ImportedList) {
  dispatch({ type: "import", active: data.active, missing: data.missing });
  toast.success(t("app.listFiles.imported", { count: data.active.length }));
  warnMissing(data.missing, onShowMissing);
}

async function importFile(context: ListContext, read: typeof commands.importModList) {
  const result = await read(context.gameId);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return;
  }
  if (result.data) applyImport(context, result.data);
}

async function importLink(context: ListContext, link: string): Promise<boolean> {
  if (!context.ready) return false;
  const trimmed = link.trim();
  if (/^(\d+|https:\/\/steamcommunity\.com\/)/i.test(trimmed)) {
    const result = await commands.importWorkshopCollection(context.gameId, trimmed);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return false;
    }
    applyImport(context, result.data);
    return true;
  }
  const result = await commands.importRentryList(context.gameId, trimmed);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return false;
  }
  applyImport(context, result.data.list);
  await context.sharedNotes.stage(result.data, context.ready.notes);
  activatePatchMod(context, result.data.patch_import);
  return true;
}

/** Reports the imported patches and activates their patch mod when the scan already has it. */
function activatePatchMod({ ready, dispatch }: ListContext, report: PatchImport | null) {
  reportPatchImport(report);
  const id = report?.patch_mod_id;
  if (!id) return;
  if (ready && id in ready.mods) dispatch({ type: "activate", id });
  else toast.info(t("patches.import.activate", { id }));
}

async function shareAnnotated(
  { gameId, ready }: ListContext,
  comments: boolean,
  patches: boolean,
): Promise<SharedList | null> {
  if (!ready) return null;
  const result = await commands.shareAnnotatedList(gameId, listToSave(ready), comments, patches);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return null;
  }
  return result.data;
}

async function shareRentry({ ready }: ListContext): Promise<SharedList | null> {
  if (!ready) return null;
  const report = buildListReport(ready.active, ready.missing, ready.mods);
  const result = await commands.shareRentryList(report);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return null;
  }
  return result.data;
}

async function appendList({ gameId, ready, dispatch, onShowMissing }: ListContext) {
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
}

async function exportList({ gameId, ready }: ListContext) {
  if (!ready) return;
  const result = await commands.exportModList(gameId, ready.active);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return;
  }
  if (result.data) {
    toast.success(t("app.listFiles.exported", { count: ready.active.length, path: result.data }));
  }
}

/** Writes the active list into one of the game's other lists: a saved game's or a server's. */
async function saveInto({ gameId, ready }: ListContext, target: string) {
  if (!ready) return;
  const result = await commands.saveListInto(gameId, target, ready.active);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return;
  }
  const { path, unknown } = result.data;
  toast.success(t("app.listFiles.savedInto", { count: ready.active.length, path }));
  if (unknown.length > 0) {
    toast.warning(
      t("app.listFiles.keptUnknown", { count: unknown.length, names: unknown.join(", ") }),
    );
  }
}

async function copyList({ ready }: ListContext) {
  if (!ready) return;
  const report = buildListReport(ready.active, ready.missing, ready.mods);
  try {
    await navigator.clipboard.writeText(report);
    toast.success(t("app.listFiles.copied", { count: listToSave(ready).length }));
  } catch {
    toast.error(t("app.clipboard.failed"));
  }
}
