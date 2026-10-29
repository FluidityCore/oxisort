import { useEffect, useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type CommandError, type ModActionResult } from "@/bindings";
import type { SteamCmdDownload, WorkshopDownload } from "@/hooks/useSteamCmdDownload";
import { describeError } from "@/lib/messages";
import { itemOf, type ModOption, type SteamCmdItems } from "@/lib/modOptions";
import type { ModsById, ScanResult } from "@/lib/types";

type ActionResult =
  { status: "ok"; data: ModActionResult } | { status: "error"; error: CommandError };

type Runner = (game: string, ids: string[]) => Promise<ActionResult>;

/** The options that download with SteamCMD, which shows their progress. */
type DownloadOption = "redownload" | "toSteamCmd";
type ImmediateOption = Exclude<ModOption, DownloadOption>;

/** The options that act at once. */
const RUNNERS: Record<ImmediateOption, Runner> = {
  deleteKeepDds: commands.deleteModsKeepDds,
  deleteAndUnsubscribe: commands.deleteAndUnsubscribeMods,
  resubscribe: commands.resubscribeMods,
  toLocal: commands.convertModsToLocal,
  toWorkshop: commands.convertModsToWorkshop,
};

type Pending = { option: ModOption; ids: string[] };

/** The Workshop item of each scanned mod that SteamCMD downloaded, refreshed after every scan. */
function useSteamCmdItems(gameId: string, scan: ScanResult): SteamCmdItems {
  const [items, setItems] = useState<SteamCmdItems>({});
  useEffect(() => {
    void commands.steamcmdMods(gameId).then((result) => {
      if (result.status === "ok")
        setItems(Object.fromEntries(result.data.map((mod) => [mod.mod_id, mod.workshop_id])));
    });
  }, [gameId, scan]);
  return items;
}

/** Reports what an action did and rescans if it did anything. */
function report(option: ImmediateOption, { done, failed }: ModActionResult, onChanged: () => void) {
  if (done.length > 0) toast.success(t(`mods.options.${option}.done`, { count: done.length }));
  for (const failure of failed)
    toast.error(t("mods.options.failed", { id: failure.mod_id, reason: failure.reason }));
  if (done.length > 0) onChanged();
}

type Item = WorkshopDownload & { modId: string };

/** The Workshop item of each mod in `ids` that has one. */
function itemsOf(ids: string[], mods: ModsById, steamcmd: SteamCmdItems): Item[] {
  return ids.flatMap((modId) => {
    const item = modId in mods ? itemOf(mods[modId], steamcmd) : null;
    return item === null ? [] : [{ id: item, name: mods[modId].name, modId }];
  });
}

/**
 * The delete and convert options of the mod menu, after the user confirms:
 * `request` opens the dialog for an option on those ids, `confirm` does it.
 * The options that download with SteamCMD open its progress instead of reporting.
 */
export function useModOptions(
  gameId: string,
  scan: ScanResult,
  mods: ModsById,
  steamcmd: SteamCmdDownload,
  onChanged: () => void,
) {
  const steamcmdItems = useSteamCmdItems(gameId, scan);
  const [pending, setPending] = useState<Pending | null>(null);

  const download = async (option: DownloadOption, ids: string[]) => {
    const items = itemsOf(ids, mods, steamcmdItems);
    const begin = (itemIds: string[]) =>
      option === "redownload"
        ? commands.redownloadSteamcmdMods(gameId, itemIds)
        : commands.convertModsToSteamcmd(
            gameId,
            items.filter((item) => itemIds.includes(item.id)).map((item) => item.modId),
          );
    await steamcmd.start(items, begin);
  };

  const run = async (option: ModOption, ids: string[]) => {
    if (option === "redownload" || option === "toSteamCmd") return download(option, ids);
    const progress = toast.loading(t("mods.options.working"));
    const result = await RUNNERS[option](gameId, ids);
    toast.dismiss(progress);
    if (result.status === "error") toast.error(describeError(result.error));
    else report(option, result.data, onChanged);
  };

  const confirm = async () => {
    if (pending === null) return;
    setPending(null);
    await run(pending.option, pending.ids);
  };

  return {
    steamcmdItems,
    option: pending?.option ?? null,
    pending: pending?.ids ?? [],
    request: (option: ModOption, ids: string[]) => setPending({ option, ids }),
    confirm,
    cancel: () => setPending(null),
  };
}
