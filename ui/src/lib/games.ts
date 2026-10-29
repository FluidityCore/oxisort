import type { GameEntry } from "@/bindings";

/** The game an instance key belongs to: the key of a game's Default instance is the game's id. */
export function gameOf(key: string): string {
  return key.split("@", 1)[0] ?? key;
}

/** The saved instance key if its game is still registered, else the first detected game, else the first. */
export function pickGame(games: GameEntry[], saved: string | null): string | null {
  if (saved !== null && games.some((game) => game.id === gameOf(saved))) return saved;
  const found = games.find((game) => game.detected);
  return (found ?? games[0])?.id ?? null;
}
