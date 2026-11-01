import { useEffect, useState } from "react";

import { commands, type GameEntry, type InstanceSummary_Serialize } from "@/bindings";

export type RecentInstance = { game: GameEntry; instance: InstanceSummary_Serialize };

async function loadRecent(games: GameEntry[]): Promise<RecentInstance[]> {
  const detected = games.filter((game) => game.detected);
  const results = await Promise.all(
    detected.map((game) => commands.listInstanceSummaries(game.id)),
  );
  return results
    .flatMap((result, index) => {
      const game = detected[index];
      if (!game || result.status === "error") return [];
      return result.data.map((instance) => ({ game, instance }));
    })
    .filter(({ instance }) => instance.last_played !== null)
    .sort((a, b) => (b.instance.last_played ?? "").localeCompare(a.instance.last_played ?? ""));
}

/** Every instance of the detected games that has been played, most recently played first. */
export function useRecentInstances(games: GameEntry[]): RecentInstance[] {
  const [recent, setRecent] = useState<RecentInstance[]>([]);
  useEffect(() => {
    let current = true;
    const load = () => loadRecent(games).then((recent) => current && setRecent(recent));
    void load();
    const timer = setInterval(() => void load(), 5_000);
    return () => {
      current = false;
      clearInterval(timer);
    };
  }, [games]);
  return recent;
}
