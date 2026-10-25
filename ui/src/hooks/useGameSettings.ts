import { useEffect, useState } from "react";

import { commands, type GameInfo, type GameSettings_Serialize } from "@/bindings";
import { describeError } from "@/lib/messages";

type GameSettingsState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; settings: GameSettings_Serialize; game: GameInfo };

/** Loads the game's saved settings and its info, once per mount. */
export function useGameSettings(gameId: string): GameSettingsState {
  const [state, setState] = useState<GameSettingsState>({ status: "loading" });

  useEffect(() => {
    void Promise.all([commands.getSettings(gameId), commands.gameInfo(gameId)]).then(
      ([settings, game]) => {
        if (settings.status === "error") {
          setState({ status: "error", message: describeError(settings.error) });
        } else if (game.status === "error") {
          setState({ status: "error", message: describeError(game.error) });
        } else {
          setState({ status: "ready", settings: settings.data, game: game.data });
        }
      },
    );
  }, [gameId]);

  return state;
}
