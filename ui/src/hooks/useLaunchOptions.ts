import { useState } from "react";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Edits how the game is started, starting from the saved settings, and saves each change. */
export function useLaunchOptions(gameId: string, saved: GameSettings_Serialize) {
  const [viaSteam, setViaSteam] = useState(saved.launch_via_steam);
  const [args, setArgs] = useState(saved.launch_args);
  const [error, setError] = useState<string | null>(null);

  /** Keeps the arguments typed and the Steam option, with this choice on top. */
  const save = async (nextViaSteam = viaSteam) => {
    setViaSteam(nextViaSteam);
    setError(null);
    const result = await commands.setLaunchOptions(gameId, nextViaSteam, args);
    if (result.status === "error") setError(describeError(result.error));
  };

  return { viaSteam, args, setArgs, error, save };
}
