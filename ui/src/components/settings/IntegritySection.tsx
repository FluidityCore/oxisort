import { useTranslation } from "react-i18next";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { Checkbox } from "@/components/ui/checkbox";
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
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={review} onCheckedChange={(next) => void change(next === true)} />
        {t("integrity.settings.openAfterScan")}
      </label>
      <p className="text-sm text-muted-foreground">{t("integrity.settings.help")}</p>
    </section>
  );
}
