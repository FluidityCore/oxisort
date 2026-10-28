import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Optimizes textures first, if the user asked for it; resolves to why it failed, or `null`. */
export type BeforeLaunch = () => Promise<string | null>;

function useLaunchAction(gameId: string, beforeLaunch: BeforeLaunch) {
  const [launching, setLaunching] = useState(false);
  const [runningGame, setRunningGame] = useState<string | null>(null);
  const [toddsFailure, setToddsFailure] = useState<string | null>(null);

  /** Launches the game, after the pre-launch step unless `prepared` says it is done or unwanted. */
  const launch = async (prepared: boolean) => {
    setLaunching(true);
    const failure = prepared ? null : await beforeLaunch();
    if (failure !== null) {
      setToddsFailure(failure);
      setLaunching(false);
      return;
    }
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
    await launch(false);
  };

  const launchAnyway = () => {
    setRunningGame(null);
    void launch(true);
  };

  const launchDespiteTodds = () => {
    setToddsFailure(null);
    void launch(true);
  };

  return {
    launching,
    runningGame,
    toddsFailure,
    checkAndLaunch,
    launchAnyway,
    launchDespiteTodds,
    cancelRunning: () => setRunningGame(null),
    cancelToddsFailure: () => setToddsFailure(null),
  };
}

/** Asks about unsaved changes before checking whether the game is running. */
export function useLaunch(
  gameId: string,
  unsaved: boolean,
  save: () => Promise<boolean>,
  beforeLaunch: BeforeLaunch,
) {
  const [asking, setAsking] = useState(false);
  const action = useLaunchAction(gameId, beforeLaunch);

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
