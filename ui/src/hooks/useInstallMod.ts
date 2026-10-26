import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

export type InstallSource = "file" | "url" | "git";

export function useInstallMod(gameId: string, onInstalled: () => void) {
  const [busy, setBusy] = useState(false);
  const install = async (source: InstallSource, value = ""): Promise<boolean> => {
    setBusy(true);
    try {
      const result =
        source === "file"
          ? await commands.installZipFile(gameId)
          : source === "url"
            ? await commands.installZipUrl(gameId, value.trim())
            : await commands.installGit(gameId, value.trim());
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return false;
      }
      if (result.data) {
        toast.success(t("app.install.installed", { name: result.data }));
        onInstalled();
      }
      return true;
    } finally {
      setBusy(false);
    }
  };
  return { busy, install };
}
