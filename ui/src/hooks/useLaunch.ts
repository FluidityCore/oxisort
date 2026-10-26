import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

function useLaunchAction(gameId: string) {
  const [launching, setLaunching] = useState(false);
  const [runningGame, setRunningGame] = useState<string | null>(null);

  const launch = async () => {
    setLaunching(true);
    const result = await commands.launchGame(gameId);
    setLaunching(false);
    if (result.status === "error") toast.error(describeError(result.error));
    else toast.success(t("app.launch.launched"));
  };

  const checkAndLaunch = async () => {
    setLaunching(true);
    const running = await commands.isGameRunning(gameId);
    if (running.status === "ok" && running.data) {
      const info = await commands.gameInfo(gameId);
      setRunningGame(info.status === "ok" ? info.data.name : gameId);
      setLaunching(false);
      return;
    }
    await launch();
  };

  const launchAnyway = () => {
    setRunningGame(null);
    void launch();
  };

  return {
    launching,
    runningGame,
    checkAndLaunch,
    launchAnyway,
    cancelRunning: () => setRunningGame(null),
  };
}

/** Asks about unsaved changes before checking whether the game is running. */
export function useLaunch(gameId: string, unsaved: boolean, save: () => Promise<boolean>) {
  const [asking, setAsking] = useState(false);
  const action = useLaunchAction(gameId);

  const request = () => {
    if (action.launching) return;
    if (unsaved) setAsking(true);
    else void action.checkAndLaunch();
  };

  const saveAndLaunch = async () => {
    setAsking(false);
    if (await save()) await action.checkAndLaunch();
  };

  const launchWithoutSaving = () => {
    setAsking(false);
    void action.checkAndLaunch();
  };

  return {
    asking,
    ...action,
    request,
    saveAndLaunch: () => void saveAndLaunch(),
    launchWithoutSaving,
    cancel: () => setAsking(false),
  };
}
