import { useEffect, useState } from "react";

import { commands, type GameEntry, type InstanceSummary_Serialize } from "@/bindings";

export type RecentInstance = { game: GameEntry; instance: InstanceSummary_Serialize };

/** Every instance of the detected games that has been opened, most recently used first. */
export function useRecentInstances(games: GameEntry[]): RecentInstance[] {
  const [recent, setRecent] = useState<RecentInstance[]>([]);
  useEffect(() => {
    let current = true;
    const detected = games.filter((game) => game.detected);
    void Promise.all(detected.map((game) => commands.listInstanceSummaries(game.id))).then(
      (results) => {
        if (!current) return;
        const all = results.flatMap((result, index) => {
          const game = detected[index];
          if (!game || result.status === "error") return [];
          return result.data.map((instance) => ({ game, instance }));
        });
        setRecent(
          all
            .filter(({ instance }) => instance.last_used !== null)
            .sort((a, b) => (b.instance.last_used ?? "").localeCompare(a.instance.last_used ?? "")),
        );
      },
    );
    return () => {
      current = false;
    };
  }, [games]);
  return recent;
}
