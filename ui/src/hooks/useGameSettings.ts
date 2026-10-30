import { useEffect, useState } from "react";

import {
  commands,
  type GameInfo,
  type GamePaths_Serialize,
  type GameSettings_Serialize,
} from "@/bindings";
import { describeError } from "@/lib/messages";

type GameSettingsState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | {
      status: "ready";
      settings: GameSettings_Serialize;
      game: GameInfo;
      /** What auto-detection finds, ignoring the saved folders; `null` when it finds nothing. */
      detected: GamePaths_Serialize | null;
    };

/** Loads the game's saved settings, its info and the paths auto-detection finds, once per mount. */
export function useGameSettings(gameId: string): GameSettingsState {
  const [state, setState] = useState<GameSettingsState>({ status: "loading" });

  useEffect(() => {
    void Promise.all([
      commands.getSettings(gameId),
      commands.gameInfo(gameId),
      commands.detectPaths(gameId),
    ]).then(([settings, game, detected]) => {
      if (settings.status === "error") {
        setState({ status: "error", message: describeError(settings.error) });
      } else if (game.status === "error") {
        setState({ status: "error", message: describeError(game.error) });
      } else {
        setState({
          status: "ready",
          settings: settings.data,
          game: game.data,
          detected: detected.status === "ok" ? detected.data : null,
        });
      }
    });
  }, [gameId]);

  return state;
}
