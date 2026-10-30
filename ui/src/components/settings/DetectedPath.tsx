import { useTranslation } from "react-i18next";

/** What auto-detection found (read-only), or that it found nothing. */
export function DetectedPath({ path }: { path: string | null }) {
  const { t } = useTranslation();
  return (
    <p data-testid="detected-path" className="text-sm break-all text-muted-foreground">
      {path ? t("settings.detected", { path }) : t("settings.notDetected")}
    </p>
  );
}
