import { useTranslation } from "react-i18next";

import { SettingToggle } from "@/components/settings/SettingToggle";
import { commands, type GameSettings_Serialize } from "@/bindings";
import { useSavedToggle } from "@/hooks/useSavedToggle";

type SortSectionProps = { gameId: string; saved: GameSettings_Serialize };

/** Dependency options: the review before sorting and alternatives. Saved as they are toggled. */
export function SortSection({ gameId, saved }: SortSectionProps) {
  const { t } = useTranslation();
  const [review, changeReview] = useSavedToggle(!saved.skip_dependency_review, (next) =>
    commands.setSkipDependencyReview(gameId, !next),
  );
  const [alternatives, changeAlternatives] = useSavedToggle(
    !saved.ignore_alternative_dependencies,
    (next) => commands.setIgnoreAlternativeDependencies(gameId, !next),
  );

  return (
    <section aria-labelledby="settings-sort" className="flex flex-col gap-2">
      <h3 id="settings-sort" className="text-sm font-medium">
        {t("settings.sort.title")}
      </h3>
      <SettingToggle
        label={t("settings.sort.reviewDependencies")}
        help={t("settings.sort.reviewHelp")}
        checked={review}
        onChange={(next) => void changeReview(next)}
      />
      <SettingToggle
        label={t("settings.sort.useAlternatives")}
        help={t("settings.sort.alternativesHelp")}
        checked={alternatives}
        onChange={(next) => void changeAlternatives(next)}
      />
    </section>
  );
}
