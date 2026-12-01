import { useEffect, useRef, useState } from "react";

import type { CommandError } from "@/bindings";
import { describeError } from "@/lib/messages";

/** A command's answer, with the error already worded for the user. */
export type Outcome<T> = { ok: true; data: T } | { ok: false; message: string };

type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: CommandError };

export function outcomeOf<T>(result: CommandResult<T>): Outcome<T> {
  return result.status === "ok"
    ? { ok: true, data: result.data }
    : { ok: false, message: describeError(result.error) };
}

/**
 * Runs `load` whenever `key` changes and keeps the last answer while the next one is on its way,
 * so a list doesn't blink between searches. `loading` is true until the answer for `key` arrives.
 */
export function useLoaded<T>(key: string, load: () => Promise<Outcome<T>>) {
  const [settled, setSettled] = useState<{ key: string; outcome: Outcome<T> } | null>(null);
  const loader = useRef(load);
  useEffect(() => {
    loader.current = load;
  });
  useEffect(() => {
    let current = true;
    void loader.current().then((outcome) => {
      if (current) setSettled({ key, outcome });
    });
    return () => {
      current = false;
    };
  }, [key]);
  return { outcome: settled?.outcome ?? null, loading: settled?.key !== key };
}
