import { useTranslation } from "react-i18next";

import { SettingToggle } from "@/components/settings/SettingToggle";
import { commands, type GameSettings_Serialize } from "@/bindings";
import { useSavedToggle } from "@/hooks/useSavedToggle";

type IntegritySectionProps = { gameId: string; saved: GameSettings_Serialize };

/** Whether the panels of duplicate and unreadable mods open after a scan. Saved as it is toggled. */
export function IntegritySection({ gameId, saved }: IntegritySectionProps) {
  const { t } = useTranslation();
  const [review, change] = useSavedToggle(saved.review_integrity_after_scan, (next) =>
    commands.setReviewIntegrityAfterScan(gameId, next),
  );

  return (
    <section aria-labelledby="settings-integrity" className="flex flex-col gap-2">
      <h3 id="settings-integrity" className="text-sm font-medium">
        {t("integrity.settings.title")}
      </h3>
      <SettingToggle
        label={t("integrity.settings.openAfterScan")}
        help={t("integrity.settings.help")}
        checked={review}
        onChange={(next) => void change(next)}
      />
    </section>
  );
}
