import { useTranslation } from "react-i18next";

import { Checkbox } from "@/components/ui/checkbox";
import { useWatchModFoldersSetting } from "@/hooks/useModFolderWatch";

/** Whether the mod folders are watched and scanned again when they change. Saved as it is toggled. */
export function WatchFoldersSection() {
  const { t } = useTranslation();
  const { watching, setWatching } = useWatchModFoldersSetting();
  return (
    <section aria-labelledby="settings-watch-folders" className="flex flex-col gap-2">
      <h3 id="settings-watch-folders" className="text-sm font-medium">
        {t("settings.watchFolders.title")}
      </h3>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={watching} onCheckedChange={(next) => void setWatching(next === true)} />
        {t("settings.watchFolders.watch")}
      </label>
      <p className="text-sm text-muted-foreground">{t("settings.watchFolders.help")}</p>
    </section>
  );
}
