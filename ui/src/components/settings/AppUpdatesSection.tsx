import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { useAppUpdateSettings } from "@/hooks/useAppUpdate";

export function AppUpdatesSection() {
  const { t } = useTranslation();
  const { version, checking, check } = useAppUpdateSettings();
  return (
    <section aria-labelledby="settings-app-updates" className="flex flex-col gap-3">
      <h3 id="settings-app-updates" className="text-sm font-medium">
        {t("settings.appUpdates.title")}
      </h3>
      <p className="text-sm text-muted-foreground">Oxisort {version}</p>
      <div>
        <Button variant="outline" disabled={checking} onClick={() => void check()}>
          {checking ? t("settings.appUpdates.checking") : t("settings.appUpdates.check")}
        </Button>
      </div>
    </section>
  );
}
