import { useEffect, useState } from "react";
import { toast } from "sonner";
import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

export function useStartOnGamesScreen() {
  const [enabled, setEnabled] = useState(false);
  useEffect(() => {
    void commands.getAppSettings().then((settings) => setEnabled(settings.start_on_games_screen));
  }, []);
  const change = async (next: boolean) => {
    const result = await commands.setStartOnGamesScreen(next);
    if (result.status === "ok") setEnabled(result.data.start_on_games_screen);
    else toast.error(describeError(result.error));
  };
  return { enabled, change };
}
