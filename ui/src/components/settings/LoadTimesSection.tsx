import { useTranslation } from "react-i18next";

import { SettingToggle } from "@/components/settings/SettingToggle";
import { commands, type GameSettings_Serialize } from "@/bindings";
import { useLoadTimes } from "@/hooks/useLoadTimes";
import { useSavedToggle } from "@/hooks/useSavedToggle";

type LoadTimesSectionProps = { gameId: string; saved: GameSettings_Serialize };

/** Whether the mod list shows each mod's load time. Saved as it is toggled. */
export function LoadTimesSection({ gameId, saved }: LoadTimesSectionProps) {
  const { t } = useTranslation();
  const { setHidden } = useLoadTimes();
  const [hide, change] = useSavedToggle(saved.hide_load_times, async (next) => {
    const result = await commands.setHideLoadTimes(gameId, next);
    if (result.status === "ok") setHidden(next);
    return result;
  });

  return (
    <section aria-labelledby="settings-load-times" className="flex flex-col gap-2">
      <h3 id="settings-load-times" className="text-sm font-medium">
        {t("loadTimes.settings.title")}
      </h3>
      <SettingToggle
        label={t("loadTimes.settings.show")}
        help={t("loadTimes.settings.help")}
        checked={!hide}
        onChange={(show) => void change(!show)}
      />
    </section>
  );
}
