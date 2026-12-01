import { useEffect, useRef, useState } from "react";

import { commands, type PortalSearchPage_Serialize } from "@/bindings";
import { useLoaded, outcomeOf } from "@/hooks/useLoaded";
import { SEARCH_DELAY_MS } from "@/lib/portal";

export type PortalSearch = ReturnType<typeof usePortalSearch>;

/**
 * The portal search of a game: the box's text (applied after a short pause), the page, and the
 * results. `version` changes when something was installed, so the badges are asked again.
 */
export function usePortalSearch(gameId: string, version: number) {
  const [input, setInput] = useState("");
  const [query, setQuery] = useState("");
  const [page, setPage] = useState(1);
  const [fresh, setFresh] = useState(0);
  const force = useRef(false);

  useEffect(() => {
    const timer = setTimeout(() => {
      setQuery(input.trim());
      setPage(1);
    }, SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  }, [input]);

  const key = [gameId, query, page, fresh, version].join("\u0000");
  const { outcome, loading } = useLoaded<PortalSearchPage_Serialize>(key, async () => {
    const refresh = force.current;
    force.current = false;
    return outcomeOf(await commands.portalSearch(gameId, query, page, refresh));
  });

  /** Fetches the portal's list again instead of using the day-old copy. */
  const refresh = () => {
    force.current = true;
    setPage(1);
    setFresh((count) => count + 1);
  };
  return { input, setInput, page, setPage, outcome, loading, refresh };
}
