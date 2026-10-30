import { useTranslation } from "react-i18next";
import { Checkbox } from "@/components/ui/checkbox";
import { useStartOnGamesScreen } from "@/hooks/useStartOnGamesScreen";

export function StartupSection() {
  const { t } = useTranslation();
  const { enabled, change } = useStartOnGamesScreen();
  return (
    <section aria-labelledby="settings-startup" className="flex flex-col gap-2">
      <h3 id="settings-startup" className="text-sm font-medium">
        {t("app.library.startupTitle")}
      </h3>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={enabled} onCheckedChange={(next) => void change(next === true)} />
        {t("app.library.startup")}
      </label>
      <p className="text-sm text-muted-foreground">{t("app.library.startupHelp")}</p>
    </section>
  );
}
