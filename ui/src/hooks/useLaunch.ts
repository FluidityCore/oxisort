import { useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/**
 * Starts the game. With unsaved changes it asks first whether to save them,
 * since the game only sees the saved list.
 */
export function useLaunch(gameId: string, unsaved: boolean, save: () => Promise<boolean>) {
  const [asking, setAsking] = useState(false);

  const launch = async () => {
    const result = await commands.launchGame(gameId);
    if (result.status === "error") toast.error(describeError(result.error));
    else toast.success("Game launched");
  };

  const request = () => {
    if (unsaved) setAsking(true);
    else void launch();
  };

  const saveAndLaunch = async () => {
    setAsking(false);
    if (await save()) await launch();
  };

  const launchWithoutSaving = () => {
    setAsking(false);
    void launch();
  };

  return {
    asking,
    request,
    saveAndLaunch: () => void saveAndLaunch(),
    launchWithoutSaving,
    cancel: () => setAsking(false),
  };
}
