import { useState } from "react";
import { commands } from "@/bindings";
import { useGameSettings } from "@/hooks/useGameSettings";
import { describeError } from "@/lib/messages";

/** Edits a separate installation; its private paths are supplied by the adapter. */
export function useSeparateVersion(gameId: string, existing = false) {
  const loaded = useGameSettings(gameId);
  const [choice, setEnabled] = useState<boolean | null>(null);
  const [folder, setFolder] = useState<string | null>(null);
  const [copyConfig, setCopyConfig] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const managed = existing && loaded.status === "ready" && !!loaded.settings.private_data_dir;
  const enabled = choice ?? managed;
  const available = loaded.status === "ready" && loaded.game.private_data;
  const gameDir = folder ?? (loaded.status === "ready" ? (loaded.settings.game_dir ?? "") : "");
  const pick = async () => {
    const result = await commands.pickInstanceGameDir();
    if (result.status === "error") setError(describeError(result.error));
    else if (result.data) {
      setFolder(result.data);
      setError(null);
    }
  };
  return {
    available,
    managed,
    needsLink: enabled && (!managed || folder !== null),
    enabled,
    setEnabled,
    gameDir,
    setFolder,
    copyConfig,
    setCopyConfig,
    error,
    pick,
  };
}

export type SeparateVersionEditor = ReturnType<typeof useSeparateVersion>;
