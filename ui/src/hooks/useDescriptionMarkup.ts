import { useEffect, useState } from "react";

import { commands, type DescriptionMarkup } from "@/bindings";

/** How the game marks up its mod descriptions, or `null` until it is known. */
export function useDescriptionMarkup(gameId: string): DescriptionMarkup | null {
  const [markup, setMarkup] = useState<DescriptionMarkup | null>(null);
  useEffect(() => {
    let cancelled = false;
    void commands.gameInfo(gameId).then((result) => {
      if (!cancelled && result.status === "ok") setMarkup(result.data.description_markup);
    });
    return () => {
      cancelled = true;
    };
  }, [gameId]);
  return markup;
}
