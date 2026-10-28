import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { Checkbox } from "@/components/ui/checkbox";
import { describeError } from "@/lib/messages";

type IntegritySectionProps = { gameId: string; saved: GameSettings_Serialize };

/** Whether the panels of duplicate and unreadable mods open after a scan. Saved as it is toggled. */
export function IntegritySection({ gameId, saved }: IntegritySectionProps) {
  const { t } = useTranslation();
  const [review, setReview] = useState(saved.review_integrity_after_scan);

  const change = async (next: boolean) => {
    const result = await commands.setReviewIntegrityAfterScan(gameId, next);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    setReview(next);
  };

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
