import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands, type GameEntry } from "@/bindings";
import { describeError } from "@/lib/messages";
import { gameOf, pickGame } from "@/lib/games";

export type LibraryScreen = "games" | "instances" | "mods";
type Selection = { gameId: string; screen: LibraryScreen; launch: boolean };
type GamesState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | ({ status: "ready"; games: GameEntry[] } & Selection);

async function loadGames(): Promise<GamesState> {
  const [listed, saved, settings] = await Promise.all([
    commands.listGames(),
    commands.selectedGame(),
    commands.getAppSettings(),
  ]);
  if (listed.status === "error") return { status: "error", message: describeError(listed.error) };
  const gameId = pickGame(listed.data, saved) ?? "";
  const openMods =
    !settings.start_on_games_screen &&
    (listed.data.some((game) => game.detected) ||
      listed.data.some((game) => game.id === gameOf(saved ?? "")));
  if (openMods) {
    const selected = await commands.selectGame(gameId);
    if (selected.status === "error")
      return { status: "error", message: describeError(selected.error) };
  }
  return {
    status: "ready",
    games: listed.data,
    gameId,
    screen: openMods ? "mods" : "games",
    launch: false,
  };
}

/** Navigation is local; only opening an instance persists its selection. */
export function useGames() {
  const [state, setState] = useState<GamesState>({ status: "loading" });
  useEffect(() => {
    void loadGames().then(setState);
  }, []);
  const navigate = (selection: Partial<Selection>) => {
    setState((current) => (current.status === "ready" ? { ...current, ...selection } : current));
  };
  const refresh = async () => {
    const result = await commands.listGames();
    if (result.status === "ok")
      setState((current) =>
        current.status === "ready" ? { ...current, games: result.data } : current,
      );
    else toast.error(describeError(result.error));
  };
  const select = async (gameId: string, launch = false) => {
    const result = await commands.selectGame(gameId);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    navigate({ gameId, screen: "mods", launch });
  };
  const browse = (screen: LibraryScreen, gameId?: string) => {
    navigate({ screen, ...(gameId === undefined ? {} : { gameId }), launch: false });
    void refresh();
  };
  return { state, select, browse, refresh };
}
