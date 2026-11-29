import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

import type { GameMemoryEvent, GameMemoryUse } from "@/lib/gameMemory";

/**
 * The memory the game of `gameId` uses while it runs from Oxisort, or `null`
 * when it isn't running. The backend reports about once a second. Every game's
 * reports are kept, so a game closing while another is open doesn't linger.
 */
export function useGameMemory(gameId: string): GameMemoryUse | null {
  const [uses, setUses] = useState<Record<string, GameMemoryUse>>({});

  useEffect(() => {
    const sample = listen<GameMemoryEvent>("game-memory", ({ payload }) => {
      const use = { bytes: payload.bytes, peakBytes: payload.peak_bytes };
      setUses((current) => ({ ...current, [payload.game_id]: use }));
    });
    const stopped = listen<string>("game-memory-stopped", ({ payload }) => {
      setUses((current) =>
        Object.fromEntries(Object.entries(current).filter(([gameId]) => gameId !== payload)),
      );
    });
    return () => {
      void sample.then((stop) => stop());
      void stopped.then((stop) => stop());
    };
  }, []);

  return uses[gameId] ?? null;
}
