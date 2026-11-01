import { t } from "i18next";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands, type SteamCmdInfo } from "@/bindings";
import { describeError } from "@/lib/messages";

/** SteamCMD's install state and options, with the actions Settings offers on them. */
export function useSteamCmd() {
  const [info, setInfo] = useState<SteamCmdInfo | null>(null);
  const [folder, setFolder] = useState("");
  const [validate, setValidate] = useState(false);
  const [busy, setBusy] = useState(false);

  const show = (next: SteamCmdInfo) => {
    setInfo(next);
    setFolder(next.custom_folder ? next.folder : "");
    setValidate(next.validate);
  };

  useEffect(() => {
    let cancelled = false;
    void commands.steamcmdInfo().then((next) => {
      if (!cancelled) show(next);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  /** Runs a command that returns SteamCMD's new state, reporting its error, and its success if named. */
  const apply = async (
    run: () => ReturnType<typeof commands.installSteamcmd>,
    done?: string,
  ): Promise<void> => {
    setBusy(true);
    const result = await run();
    setBusy(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    show(result.data);
    if (done) toast.success(done);
  };

  const install = () => apply(() => commands.installSteamcmd(), t("steamcmd.installed"));
  /** Keeps the folder typed and the validate option, with this choice on top. */
  const save = (nextValidate = validate) => {
    setValidate(nextValidate);
    return apply(() => commands.setSteamcmdOptions(folder.trim() || null, nextValidate));
  };

  const clearCache = async () => {
    setBusy(true);
    const result = await commands.clearSteamcmdCache();
    setBusy(false);
    if (result.status === "error") toast.error(describeError(result.error));
    else toast.success(t("steamcmd.cacheCleared"));
  };

  return { info, folder, setFolder, validate, busy, install, save, clearCache };
}
