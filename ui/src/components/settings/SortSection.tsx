import { useTranslation } from "react-i18next";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { Checkbox } from "@/components/ui/checkbox";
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
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={review} onCheckedChange={(next) => void changeReview(next === true)} />
        {t("settings.sort.reviewDependencies")}
      </label>
      <p className="text-sm text-muted-foreground">{t("settings.sort.reviewHelp")}</p>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox
          checked={alternatives}
          onCheckedChange={(next) => void changeAlternatives(next === true)}
        />
        {t("settings.sort.useAlternatives")}
      </label>
      <p className="text-sm text-muted-foreground">{t("settings.sort.alternativesHelp")}</p>
    </section>
  );
}
