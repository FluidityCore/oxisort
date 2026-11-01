import { useTranslation } from "react-i18next";

import { SettingToggle } from "@/components/settings/SettingToggle";
import { useAppUpdateSettings } from "@/hooks/useAppUpdate";
import { useUpdateDatabasesOnStart } from "@/hooks/useDatabaseUpdate";
import { useCheckModUpdatesOnStart } from "@/hooks/useModUpdates";
import { useStartOnGamesScreen } from "@/hooks/useStartOnGamesScreen";

/** What Oxisort does each time it starts. Each option is saved as it is toggled. */
export function StartupSection() {
  const { t } = useTranslation();
  const gamesScreen = useStartOnGamesScreen();
  const appUpdates = useAppUpdateSettings();
  const databases = useUpdateDatabasesOnStart();
  const modUpdates = useCheckModUpdatesOnStart();
  return (
    <section aria-labelledby="settings-startup" className="flex flex-col gap-4 @3xl:row-span-2">
      <h3 id="settings-startup" className="text-sm font-medium">
        {t("app.library.startupTitle")}
      </h3>
      <SettingToggle
        label={t("app.library.startup")}
        help={t("app.library.startupHelp")}
        checked={gamesScreen.enabled}
        onChange={(next) => void gamesScreen.change(next)}
      />
      <SettingToggle
        label={t("settings.appUpdates.checkOnStart")}
        help={t("settings.appUpdates.checkOnStartHelp")}
        checked={appUpdates.enabled}
        onChange={(next) => void appUpdates.setStartupCheck(next)}
      />
      <SettingToggle
        label={t("settings.databases.updateOnStart")}
        help={t("settings.databases.updateOnStartHelp")}
        checked={databases.enabled}
        onChange={(next) => void databases.save(next)}
      />
      <SettingToggle
        label={t("settings.modUpdates.checkOnStart")}
        help={t("settings.modUpdates.checkOnStartHelp")}
        checked={modUpdates.enabled}
        onChange={(next) => void modUpdates.save(next)}
      />
    </section>
  );
}
