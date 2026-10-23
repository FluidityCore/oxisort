import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Loads the manual game folder setting and saves changes to it. */
export function useGameFolder(gameId: string, open: boolean, onSaved: () => void) {
  const [folder, setFolder] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    void commands.getSettings(gameId).then((result) => {
      if (result.status === "ok") setFolder(result.data.game_dir ?? "");
    });
  }, [gameId, open]);

  /** Editing the folder clears the previous validation error. */
  const edit = (value: string) => {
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

  return { folder, edit, error, apply };
}
