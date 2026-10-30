import { useEffect, useState } from "react";

import { commands, type LogContent, type LogFile } from "@/bindings";
import { describeError } from "@/lib/messages";

export type LogsState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; files: LogFile[]; selected: string | null; content: LogContent | null };

/** Reads the game's log files: the newest by default, or the one `select` picks. */
export function useLogs(gameId: string, initialFile?: string) {
  const [state, setState] = useState<LogsState>({ status: "loading" });
  const [wanted, setWanted] = useState<string | null>(initialFile ?? null);
  const [reloads, setReloads] = useState(0);

  useEffect(() => {
    let current = true;
    void loadLog(gameId, wanted).then((loaded) => {
      if (current) setState(loaded);
    });
    return () => {
      current = false;
    };
  }, [gameId, wanted, reloads]);

  const select = (name: string) => {
    setState({ status: "loading" });
    setWanted(name);
  };
  const refresh = () => {
    setState({ status: "loading" });
    setReloads((count) => count + 1);
  };
  return { state, select, refresh };
}

/** The log `wanted` if it still exists, else the newest one. */
async function loadLog(gameId: string, wanted: string | null): Promise<LogsState> {
  const listed = await commands.listLogs(gameId);
  if (listed.status === "error") return { status: "error", message: describeError(listed.error) };
  const files = listed.data;
  const selected = files.find((file) => file.name === wanted)?.name ?? files[0]?.name ?? null;
  if (selected === null) return { status: "ready", files, selected, content: null };
  const read = await commands.readLog(gameId, selected);
  if (read.status === "error") return { status: "error", message: describeError(read.error) };
  return { status: "ready", files, selected, content: read.data };
}
