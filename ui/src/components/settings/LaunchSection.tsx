import { useTranslation } from "react-i18next";

import type { GameInfo, GameSettings_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { useLaunchOptions } from "@/hooks/useLaunchOptions";

type LaunchSectionProps = {
  gameId: string;
  game: GameInfo;
  saved: GameSettings_Serialize;
  onSaved: () => void;
};

/** How Play starts the game: through Steam (when the game is on Steam) and extra arguments. */
export function LaunchSection({ gameId, game, saved, onSaved }: LaunchSectionProps) {
  const { t } = useTranslation();
  const { viaSteam, setViaSteam, args, setArgs, error, save } = useLaunchOptions(
    gameId,
    saved,
    onSaved,
  );
  return (
    <section aria-labelledby="settings-launch" className="flex flex-col gap-2">
      <h3 id="settings-launch" className="text-sm font-medium">
        {t("settings.launch.title")}
      </h3>
      {game.steam && !saved.private_data_dir && (
        <label className="flex items-center gap-2 text-sm">
          <Checkbox checked={viaSteam} onCheckedChange={(next) => setViaSteam(next === true)} />
          {t("settings.launch.viaSteam")}
        </label>
      )}
      <Input
        value={args}
        onChange={(e) => setArgs(e.target.value)}
        placeholder={t("settings.launch.argsPlaceholder")}
        aria-label={t("settings.launch.args")}
      />
      <p className="text-sm text-muted-foreground">{t("settings.launch.argsHelp")}</p>
      {error && <p className="text-sm text-destructive">{error}</p>}
      <div className="flex justify-end">
        <Button onClick={() => void save()}>{t("settings.launch.save")}</Button>
      </div>
    </section>
  );
}
