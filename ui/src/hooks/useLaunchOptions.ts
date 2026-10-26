import { useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Edits how the game is started, starting from the saved settings, and saves the changes. */
export function useLaunchOptions(
  gameId: string,
  saved: GameSettings_Serialize,
  onSaved: () => void,
) {
  const [viaSteam, setViaSteam] = useState(saved.launch_via_steam);
  const [args, setArgs] = useState(saved.launch_args);
  const [error, setError] = useState<string | null>(null);

  const save = async () => {
    setError(null);
    const result = await commands.setLaunchOptions(gameId, viaSteam, args);
    if (result.status === "error") {
      setError(describeError(result.error));
      return;
    }
    toast.success(t("app.launch.optionsSaved"));
    onSaved();
  };

  return { viaSteam, setViaSteam, args, setArgs, error, save };
}
