import { useSyncExternalStore } from "react";
import { toast } from "sonner";

import { commands, type BlacklistedMod } from "@/bindings";
import { describeError } from "@/lib/messages";

type Choice = "download" | "skip" | "cancel";

/** The blacklisted items waiting for the user to decide what to do with them. */
type Pending = { items: BlacklistedMod[]; decide: (choice: Choice) => void };

let pending: Pending | null = null;
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function ask(items: BlacklistedMod[]): Promise<Choice> {
  return new Promise((resolve) => {
    pending = {
      items,
      decide: (choice) => {
        pending = null;
        listeners.forEach((listener) => listener());
        resolve(choice);
      },
    };
    listeners.forEach((listener) => listener());
  });
}

/**
 * Which of the Workshop `ids` to download. Items the game's Steam DB blacklists
 * are listed with their reason first, and the user chooses to download them
 * anyway, skip them or cancel everything (`null`, also when nothing is left).
 * Without a database, or when it can't be read, every id goes ahead.
 */
export async function withoutBlacklisted(gameId: string, ids: string[]): Promise<string[] | null> {
  const found = await commands.blacklistedMods(gameId, ids);
  if (found.status === "error") {
    toast.error(describeError(found.error));
    return ids;
  }
  if (found.data.length === 0) return ids;
  const choice = await ask(found.data);
  if (choice === "cancel") return null;
  if (choice === "download") return ids;
  const blocked = new Set(found.data.map((item) => item.remote_id));
  const kept = ids.filter((id) => !blocked.has(id));
  return kept.length > 0 ? kept : null;
}

/** The blacklisted items being asked about, and how to answer; `null` while none are. */
export function useBlacklistQuestion(): Pending | null {
  return useSyncExternalStore(subscribe, () => pending);
}
