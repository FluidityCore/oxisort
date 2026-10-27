import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { Checkbox } from "@/components/ui/checkbox";
import { describeError } from "@/lib/messages";

type SortSectionProps = { gameId: string; saved: GameSettings_Serialize };

/** Whether sorting first reviews the active mods' missing dependencies. Saved as it is toggled. */
export function SortSection({ gameId, saved }: SortSectionProps) {
  const { t } = useTranslation();
  const [review, setReview] = useState(!saved.skip_dependency_review);

  const change = async (next: boolean) => {
    const result = await commands.setSkipDependencyReview(gameId, !next);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    setReview(next);
  };

  return (
    <section aria-labelledby="settings-sort" className="flex flex-col gap-2">
      <h3 id="settings-sort" className="text-sm font-medium">
        {t("settings.sort.title")}
      </h3>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={review} onCheckedChange={(next) => void change(next === true)} />
        {t("settings.sort.reviewDependencies")}
      </label>
      <p className="text-sm text-muted-foreground">{t("settings.sort.reviewHelp")}</p>
    </section>
  );
}
