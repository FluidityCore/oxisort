import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Optimizes textures first, if the user asked for it; resolves to why it failed, or `null`. */
export type BeforeLaunch = () => Promise<string | null>;
export type GameLaunch = { gameId: string; at: number };

/** Says the game launched, naming the active mods it left out because they aren't installed. */
function notifyLaunched(leftOut: string[]) {
  if (leftOut.length === 0) toast.success(t("app.launch.launched"));
  else toast.warning(t("app.launch.launchedWithout", { ids: leftOut.join(", ") }));
}

function useLaunchExecution(gameId: string, beforeLaunch: BeforeLaunch) {
  const [launching, setLaunching] = useState(false);
  const [toddsFailure, setToddsFailure] = useState<string | null>(null);
  const [lastLaunch, setLastLaunch] = useState<GameLaunch | null>(null);

  /** Launches the game, after the pre-launch step unless `prepared` says it is done or unwanted. */
  const launch = async (prepared: boolean) => {
    setLaunching(true);
    const failure = prepared ? null : await beforeLaunch();
    if (failure !== null) {
      setToddsFailure(failure);
      setLaunching(false);
      return;
    }
    const at = Date.now();
    const result = await commands.launchGame(gameId);
    setLaunching(false);
    if (result.status === "error") toast.error(describeError(result.error));
    else {
      setLastLaunch({ gameId, at });
      notifyLaunched(result.data);
    }
  };

  const launchDespiteTodds = () => {
    setToddsFailure(null);
    void launch(true);
  };
  return {
    launching,
    setLaunching,
    lastLaunch,
    toddsFailure,
    launch,
    launchDespiteTodds,
    cancelToddsFailure: () => setToddsFailure(null),
  };
}

/** A save that loads its own mod list, not the launched one, and how the launch goes on. */
type DifferingSave = { save: string; prepared: boolean };

/** Asks before launching when continuing the latest save wouldn't use the launched list. */
function useSaveListCheck(gameId: string, action: ReturnType<typeof useLaunchExecution>) {
  const [differing, setDiffering] = useState<DifferingSave | null>(null);

  const checkSaveAndLaunch = async (prepared: boolean) => {
    action.setLaunching(true);
    const result = await commands.differingSaveList(gameId);
    if (result.status === "ok" && result.data !== null) {
      setDiffering({ save: result.data, prepared });
      action.setLaunching(false);
      return;
    }
    await action.launch(prepared);
  };

  const writeThenLaunch = async (pending: DifferingSave) => {
    action.setLaunching(true);
    const written = await commands.writeLaunchListIntoSave(gameId);
    if (written.status === "ok") return action.launch(pending.prepared);
    toast.error(describeError(written.error));
    action.setLaunching(false);
  };

  /** Closes the question, then goes on with the launch, writing the save first if `write`. */
  const resolve = (write: boolean) => {
    if (!differing) return;
    setDiffering(null);
    void (write ? writeThenLaunch(differing) : action.launch(differing.prepared));
  };
  return {
    differingSave: differing?.save ?? null,
    checkSaveAndLaunch,
    writeSaveAndLaunch: () => resolve(true),
    launchDespiteSave: () => resolve(false),
    cancelDifferingSave: () => setDiffering(null),
  };
}

function useLaunchAction(gameId: string, beforeLaunch: BeforeLaunch) {
  const action = useLaunchExecution(gameId, beforeLaunch);
  const saveList = useSaveListCheck(gameId, action);
  const [runningGame, setRunningGame] = useState<string | null>(null);
  const checkAndLaunch = async () => {
    action.setLaunching(true);
    const running = await commands.isGameRunning(gameId);
    if (running.status === "ok" && running.data) {
      const info = await commands.gameInfo(gameId);
      setRunningGame(info.status === "ok" ? info.data.name : gameId);
      action.setLaunching(false);
      return;
    }
    await saveList.checkSaveAndLaunch(false);
  };
  const launchAnyway = () => {
    setRunningGame(null);
    void saveList.checkSaveAndLaunch(true);
  };
  return {
    ...action,
    ...saveList,
    runningGame,
    checkAndLaunch,
    launchAnyway,
    cancelRunning: () => setRunningGame(null),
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
