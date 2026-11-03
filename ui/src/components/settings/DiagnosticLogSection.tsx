import { useTranslation } from "react-i18next";

import { SettingToggle } from "@/components/settings/SettingToggle";
import { useDiagnosticLog } from "@/hooks/useDiagnosticLog";

/** Whether Oxisort's log keeps debug detail, not only warnings and errors. Saved as it is toggled. */
export function DiagnosticLogSection() {
  const { t } = useTranslation();
  const { enabled, save } = useDiagnosticLog();
  return (
    <section aria-labelledby="settings-diagnostic-log" className="flex flex-col gap-4">
      <h3 id="settings-diagnostic-log" className="text-sm font-medium">
        {t("settings.diagnosticLog.title")}
      </h3>
      <SettingToggle
        label={t("settings.diagnosticLog.enable")}
        help={t("settings.diagnosticLog.help")}
        checked={enabled}
        onChange={(next) => void save(next)}
      />
    </section>
  );
}
