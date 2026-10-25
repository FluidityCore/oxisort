import type { GameEntry } from "@/bindings";

/** The saved game if it is still registered, else the first detected one, else the first. */
export function pickGame(games: GameEntry[], saved: string | null): string | null {
  const found = games.find((game) => game.id === saved) ?? games.find((game) => game.detected);
  return (found ?? games[0])?.id ?? null;
}
