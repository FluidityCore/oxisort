import { useState } from "react";

import { commands } from "@/bindings";

/**
 * Wraps a save so it first checks whether the game is running: the game rewrites
 * its active list when it closes, so a save made meanwhile would be lost.
 * `running` holds the game's name while the user is being asked.
 */
export function useRunningSaveGuard(gameId: string, save: () => Promise<boolean>) {
  const [running, setRunning] = useState<string | null>(null);

  const request = async (): Promise<boolean> => {
    const check = await commands.isGameRunning(gameId);
    if (check.status !== "ok" || !check.data) return save();
    const info = await commands.gameInfo(gameId);
    setRunning(info.status === "ok" ? info.data.name : gameId);
    return false;
  };

  const saveAnyway = () => {
    setRunning(null);
    void save();
  };

  return { running, request, saveAnyway, cancel: () => setRunning(null) };
}
