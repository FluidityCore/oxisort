import { useEffect, useState } from "react";
import { t } from "i18next";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** What `install_app_update` reports while it downloads (`app-update-progress`). */
interface UpdateProgress {
  downloaded: number;
  total: number | null;
}

let startupCheckStarted = false;

function announce(latest: string): void {
  toast(t("app.update.available", { version: latest }), {
    action: {
      label: t("app.update.installNow"),
      onClick: () => void install(),
    },
    cancel: {
      label: t("app.update.openRelease"),
      onClick: () => void commands.openAppRelease(),
    },
  });
}

function progressText({ downloaded, total }: UpdateProgress): string {
  if (!total) return t("app.update.downloading");
  return t("app.update.downloadingPercent", { percent: Math.floor((downloaded / total) * 100) });
}

/** Downloads and installs the update; on success the app closes and restarts. */
async function install(): Promise<void> {
  const id = toast.loading(t("app.update.downloading"));
  const unlisten = await listen<UpdateProgress>("app-update-progress", (event) => {
    toast.loading(progressText(event.payload), { id });
  });
  const result = await commands.installAppUpdate();
  unlisten();
  if (result.status === "error") {
    toast.error(t("app.update.installFailed"), { id, description: describeError(result.error) });
  }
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

/** Looks for a newer Oxisort release on demand, and says what it found. */
export function useAppUpdateCheck() {
  const [checking, setChecking] = useState(false);

  const check = async () => {
    setChecking(true);
    const result = await commands.checkAppUpdate();
    setChecking(false);
    if (result.status === "error") toast.error(t("app.update.checkFailed"));
    else if (result.data.newer) announce(result.data.latest);
    else toast.success(t("app.update.upToDate"));
  };

  return { checking, check };
}

/** The running version of Oxisort, empty until it is known. */
export function useAppVersion(): string {
  const [version, setVersion] = useState("");
  useEffect(() => {
    void commands.currentAppVersion().then(setVersion);
  }, []);
  return version;
}

export function useAppUpdateSettings() {
  const [enabled, setEnabled] = useState(true);
  const version = useAppVersion();
  const { checking, check } = useAppUpdateCheck();

  useEffect(() => {
    void commands.getAppSettings().then((result) => {
      setEnabled(result.check_updates_on_start);
    });
  }, []);

  const setStartupCheck = async (next: boolean) => {
    const result = await commands.setCheckUpdatesOnStart(next);
    if (result.status === "ok") setEnabled(result.data.check_updates_on_start);
    else toast.error(t("app.update.saveFailed"));
  };

  return { enabled, version, checking, setStartupCheck, check };
}
