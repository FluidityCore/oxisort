import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Edits the manual game folder, starting from its saved value, and saves changes to it. */
export function useGameFolder(gameId: string, saved: string, onSaved: () => void) {
  const [folder, setFolder] = useState(saved);
  const [error, setError] = useState<string | null>(null);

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
    toast.success(gameDir ? t("app.gameFolder.saved") : t("app.gameFolder.auto"));
    onSaved();
  };

  return { folder, edit, error, apply };
}
