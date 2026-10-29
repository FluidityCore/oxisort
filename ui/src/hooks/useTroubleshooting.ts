import { t } from "i18next";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands, type ConfigResetInfo } from "@/bindings";
import { useSteamUtilities } from "@/hooks/useSteamUtilities";
import { describeError } from "@/lib/messages";

/** Reset groups that change what a scan finds (the game's own active list). */
const RESCAN_AFTER = new Set(["game-settings"]);

/**
 * The troubleshooting dialog: what can be reset, resetting a group once the
 * user confirms it, verifying the game's files and the Steam utilities. `onRescan` runs after a
 * reset that changes the mod list (it asks before discarding unsaved changes).
 */
export function useTroubleshooting(gameId: string, onRescan: () => void) {
  const [open, setOpen] = useState(false);
  const [resets, setResets] = useState<ConfigResetInfo[] | null>(null);
  const [canVerifyFiles, setCanVerifyFiles] = useState(false);
  const [pending, setPending] = useState<ConfigResetInfo | null>(null);
  const steam = useSteamUtilities(gameId);

  useEffect(() => {
    if (!open) return;
    let current = true;
    void Promise.all([commands.listConfigResets(gameId), commands.gameInfo(gameId)]).then(
      ([listed, game]) => {
        if (!current) return;
        if (listed.status === "error") toast.error(describeError(listed.error));
        else setResets(listed.data);
        if (game.status === "ok") setCanVerifyFiles(game.data.steam);
      },
    );
    return () => {
      current = false;
    };
  }, [gameId, open]);

  const reset = async (target: ConfigResetInfo) => {
    const result = await commands.resetConfig(gameId, target.id);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    const { moved, failed } = result.data;
    if (moved.length > 0) toast.success(t("troubleshooting.moved", { count: moved.length }));
    for (const failure of failed)
      toast.error(t("troubleshooting.moveFailed", { file: failure.file, reason: failure.reason }));
    setResets((current) => current && current.filter((reset) => reset.id !== target.id));
    if (moved.length > 0 && RESCAN_AFTER.has(target.id)) {
      setOpen(false);
      onRescan();
    }
  };

  const confirm = () => {
    if (pending) void reset(pending);
    setPending(null);
  };

  const verifyFiles = async () => {
    const result = await commands.verifyGameFiles(gameId);
    if (result.status === "error") toast.error(describeError(result.error));
    else toast.success(t("troubleshooting.verifying"));
  };

  const openConfigFolder = async () => {
    const result = await commands.openFolder(gameId, { kind: "Config" });
    if (result.status === "error") toast.error(describeError(result.error));
  };

  return {
    open,
    setOpen,
    resets,
    canVerifyFiles,
    steam,
    pending,
    request: setPending,
    confirm,
    cancel: () => setPending(null),
    verifyFiles: () => void verifyFiles(),
    openConfigFolder: () => void openConfigFolder(),
  };
}
