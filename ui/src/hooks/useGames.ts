import { useCallback, useEffect, useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type GameEntry } from "@/bindings";
import { describeError } from "@/lib/messages";
import { pickGame } from "@/lib/games";

type GamesState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; games: GameEntry[]; gameId: string };

/** Loads the registered games and the saved selection, and saves the new selection on change. */
export function useGames() {
  const [state, setState] = useState<GamesState>({ status: "loading" });

  useEffect(() => {
    void Promise.all([commands.listGames(), commands.selectedGame()]).then(([listed, saved]) => {
      if (listed.status === "error") {
        setState({ status: "error", message: describeError(listed.error) });
        return;
      }
      const gameId = pickGame(listed.data, saved);
      setState(
        gameId === null
          ? { status: "error", message: t("app.games.none") }
          : { status: "ready", games: listed.data, gameId },
      );
    });
  }, []);

  const select = useCallback((gameId: string) => {
    setState((current) => (current.status === "ready" ? { ...current, gameId } : current));
    void commands.selectGame(gameId).then((result) => {
      if (result.status === "error") toast.error(describeError(result.error));
    });
  }, []);

  return { state, select };
}
