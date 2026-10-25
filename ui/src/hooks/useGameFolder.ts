import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Loads the manual game folder setting and the game's name, and saves changes to the folder. */
export function useGameFolder(gameId: string, open: boolean, onSaved: () => void) {
  const [folder, setFolder] = useState("");
  const [gameName, setGameName] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Typing before the setting loads wins over the loaded value.
  const edited = useRef(false);

  useEffect(() => {
    if (!open) return;
    edited.current = false;
    void commands.getSettings(gameId).then((result) => {
      if (result.status === "ok" && !edited.current) setFolder(result.data.game_dir ?? "");
    });
    void commands.gameInfo(gameId).then((result) => {
      if (result.status === "ok") setGameName(result.data.name);
    });
  }, [gameId, open]);

  /** Editing the folder clears the previous validation error. */
  const edit = (value: string) => {
    edited.current = true;
    setFolder(value);
    setError(null);
  };

  /** `null` clears the setting and goes back to auto-detection. */
  const apply = async (gameDir: string | null) => {
    setError(null);
    const result = await commands.setGameDir(gameId, gameDir);
    if (result.status === "error") {
      setError(describeError(result.error));
      return;
    }
    toast.success(gameDir ? "Game folder saved" : "Using auto-detection");
    onSaved();
  };

  return { folder, gameName, edit, error, apply };
}
