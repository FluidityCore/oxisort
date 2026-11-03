import { useTranslation } from "react-i18next";

import { SettingToggle } from "@/components/settings/SettingToggle";
import { useWatchModFoldersSetting } from "@/hooks/useModFolderWatch";

/** Whether the mod folders are watched and scanned again when they change. Saved as it is toggled. */
export function WatchFoldersSection() {
  const { t } = useTranslation();
  const { watching, setWatching } = useWatchModFoldersSetting();
  return (
    <section aria-labelledby="settings-watch-folders" className="flex flex-col gap-4">
      <h3 id="settings-watch-folders" className="text-sm font-medium">
        {t("settings.watchFolders.title")}
      </h3>
      <SettingToggle
        label={t("settings.watchFolders.watch")}
        help={t("settings.watchFolders.help")}
        checked={watching}
        onChange={(next) => void setWatching(next)}
      />
    </section>
  );
}
