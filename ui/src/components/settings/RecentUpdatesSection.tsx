import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { Input } from "@/components/ui/input";
import { describeError } from "@/lib/messages";
import { RECENT_DAYS } from "@/lib/recentUpdates";

type RecentUpdatesSectionProps = {
  gameId: string;
  saved: GameSettings_Serialize;
  /** Called once the new number of days is saved, so the lists use it at once. */
  onChanged: (days: number) => void;
};

/** How many days back a mod counts as recently updated. Saved when the field loses focus. */
export function RecentUpdatesSection({ gameId, saved, onChanged }: RecentUpdatesSectionProps) {
  const { t } = useTranslation();
  const [days, setDays] = useState(saved.recent_update_days ?? RECENT_DAYS);
  const [text, setText] = useState(String(days));

  const commit = async () => {
    const next = Number.parseInt(text, 10);
    if (Number.isNaN(next) || next < 1 || next === days) {
      setText(String(days));
      return;
    }
    const result = await commands.setRecentUpdateDays(gameId, next);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      setText(String(days));
      return;
    }
    setDays(next);
    onChanged(next);
  };

  return (
    <section aria-labelledby="settings-recent" className="flex flex-col gap-2">
      <h3 id="settings-recent" className="text-sm font-medium">
        {t("recent.settings.title")}
      </h3>
      <label className="flex items-center gap-2 text-sm">
        {t("recent.settings.days")}
        <Input
          type="number"
          min={1}
          className="w-24"
          value={text}
          onChange={(event) => setText(event.target.value)}
          onBlur={() => void commit()}
          onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
        />
      </label>
      <p className="text-sm text-muted-foreground">{t("recent.settings.help")}</p>
    </section>
  );
}
