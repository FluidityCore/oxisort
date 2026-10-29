import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";

import { commands } from "@/bindings";
import type { ScanResult } from "@/lib/types";

type LoadTimes = {
  /** Milliseconds each mod took to load, by mod id; `null` while hidden or unknown. */
  times: ReadonlyMap<string, number> | null;
  /** Shows or hides the times after the setting was saved. */
  setHidden: (hidden: boolean) => void;
  /** Reads the times again, e.g. after the game ran. */
  reload: () => void;
};

const NONE: LoadTimes = { times: null, setHidden: () => undefined, reload: () => undefined };
const LoadTimesContext = createContext<LoadTimes>(NONE);

type ProviderProps = { gameId: string; children: ReactNode };

/** Gives the mod rows the load times the game reported, unless the user hid them. */
export function LoadTimesProvider({ gameId, children }: ProviderProps) {
  const [hidden, setHidden] = useState(true);
  const [times, setTimes] = useState<ReadonlyMap<string, number> | null>(null);
  const [loads, setLoads] = useState(0);
  const reload = useCallback(() => setLoads((count) => count + 1), []);

  useEffect(() => {
    let current = true;
    void commands.getSettings(gameId).then((result) => {
      if (current) setHidden(result.status !== "ok" || result.data.hide_load_times);
    });
    return () => {
      current = false;
    };
  }, [gameId]);

  useEffect(() => {
    let current = true;
    void commands.getModLoadTimes(gameId).then((result) => {
      if (!current) return;
      const found = result.status === "ok" ? Object.entries(result.data) : [];
      setTimes(found.length > 0 ? new Map(found) : null);
    });
    return () => {
      current = false;
    };
  }, [gameId, loads]);

  const value = useMemo(
    () => ({ times: hidden ? null : times, setHidden, reload }),
    [hidden, times, reload],
  );
  return <LoadTimesContext.Provider value={value}>{children}</LoadTimesContext.Provider>;
}

export function useLoadTimes(): LoadTimes {
  return useContext(LoadTimesContext);
}

/** Reads the load times again after each scan, so a game run since is taken into account. */
export function useReloadLoadTimes(scan: ScanResult | null): void {
  const { reload } = useLoadTimes();
  useEffect(() => {
    if (scan) reload();
  }, [scan, reload]);
}
