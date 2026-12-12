import { useTranslation } from "react-i18next";

import type { GameInfo, GameSettings_Serialize } from "@/bindings";
import { AdvancedOptions } from "@/components/settings/AdvancedOptions";
import { SettingToggle } from "@/components/settings/SettingToggle";
import { Input } from "@/components/ui/input";
import { useLaunchOptions } from "@/hooks/useLaunchOptions";

type LaunchSectionProps = { gameId: string; game: GameInfo; saved: GameSettings_Serialize };

/** How Play starts the game: through Steam (when the game is on Steam) and extra arguments. */
export function LaunchSection({ gameId, game, saved }: LaunchSectionProps) {
  const { t } = useTranslation();
  const { viaSteam, args, setArgs, error, save } = useLaunchOptions(gameId, saved);
  return (
    <section aria-labelledby="settings-launch" className="flex flex-col gap-2">
      <h3 id="settings-launch" className="text-sm font-medium">
        {t("settings.launch.title")}
      </h3>
      {game.steam && !saved.private_data_dir && (
        <SettingToggle
          label={t("settings.launch.viaSteam")}
          checked={viaSteam}
          onChange={(next) => void save(next)}
        />
      )}
      <label className="flex flex-col gap-1.5 text-sm">
        {t("settings.launch.args")}
        <Input
          value={args}
          onChange={(e) => setArgs(e.target.value)}
          onBlur={() => void save()}
          placeholder={
            game.terms.launch_example
              ? t("settings.launch.argsPlaceholder", { example: game.terms.launch_example })
              : t("settings.launch.argsPlaceholderPlain")
          }
        />
      </label>
      <p className="text-sm text-muted-foreground">{t("settings.launch.argsHelp")}</p>
      <AdvancedOptions>
        <p className="text-sm text-muted-foreground">{t("settings.launch.argsAdvanced")}</p>
      </AdvancedOptions>
      {error && <p className="text-sm text-destructive">{error}</p>}
    </section>
  );
}
