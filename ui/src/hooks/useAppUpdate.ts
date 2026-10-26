import { useEffect, useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";

let startupCheckStarted = false;

function announce(latest: string): void {
  toast(t("app.update.available", { version: latest }), {
    action: {
      label: t("app.update.openRelease"),
      onClick: () => void commands.openAppRelease(),
    },
  });
}

export function useStartupAppUpdate(): void {
  useEffect(() => {
    if (startupCheckStarted) return;
    startupCheckStarted = true;
    void commands.getAppSettings().then(async (settings) => {
      if (!settings.check_updates_on_start) return;
      const result = await commands.checkAppUpdate();
      if (result.status === "ok" && result.data.newer) announce(result.data.latest);
    });
  }, []);
}

export function useAppUpdateSettings() {
  const [enabled, setEnabled] = useState(true);
  const [version, setVersion] = useState("");
  const [checking, setChecking] = useState(false);

  useEffect(() => {
    void commands.getAppSettings().then((result) => {
      setEnabled(result.check_updates_on_start);
    });
    void commands.currentAppVersion().then(setVersion);
  }, []);

  const setStartupCheck = async (next: boolean) => {
    const result = await commands.setCheckUpdatesOnStart(next);
    if (result.status === "ok") setEnabled(result.data.check_updates_on_start);
    else toast.error(t("app.update.saveFailed"));
  };

  const check = async () => {
    setChecking(true);
    const result = await commands.checkAppUpdate();
    setChecking(false);
    if (result.status === "error") toast.error(t("app.update.checkFailed"));
    else if (result.data.newer) announce(result.data.latest);
    else toast.success(t("app.update.upToDate"));
  };

  return { enabled, version, checking, setStartupCheck, check };
}
