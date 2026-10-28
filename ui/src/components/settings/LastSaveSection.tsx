import { useTranslation } from "react-i18next";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { Checkbox } from "@/components/ui/checkbox";
import { useSavedToggle } from "@/hooks/useSavedToggle";

type LastSaveSectionProps = {
  gameId: string;
  saved: GameSettings_Serialize;
  /** Called once the new value is saved, so the list can start or stop comparing. */
  onChanged: (enabled: boolean) => void;
};

/** Whether the lists are compared with the latest save. Saved as it is toggled. */
export function LastSaveSection({ gameId, saved, onChanged }: LastSaveSectionProps) {
  const { t } = useTranslation();
  const [compare, change] = useSavedToggle(saved.compare_last_save, async (next) => {
    const result = await commands.setCompareLastSave(gameId, next);
    if (result.status === "ok") onChanged(next);
    return result;
  });

  return (
    <section aria-labelledby="settings-last-save" className="flex flex-col gap-2">
      <h3 id="settings-last-save" className="text-sm font-medium">
        {t("lastSave.settings.title")}
      </h3>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={compare} onCheckedChange={(next) => void change(next === true)} />
        {t("lastSave.settings.compare")}
      </label>
      <p className="text-sm text-muted-foreground">{t("lastSave.settings.help")}</p>
    </section>
  );
}
