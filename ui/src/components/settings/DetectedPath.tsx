import { Fragment } from "react";
import { useTranslation } from "react-i18next";

/** What auto-detection found (read-only), or that it found nothing. */
export function DetectedPath({ path }: { path: string | null }) {
  const { t } = useTranslation();
  return (
    <p data-testid="detected-path" className="text-sm text-muted-foreground">
      {path ? <BreakablePath text={t("settings.detected", { path })} /> : t("settings.notDetected")}
    </p>
  );
}

/** A path that wraps after its separators instead of in the middle of a folder name. */
function BreakablePath({ text }: { text: string }) {
  return text.split(/(?<=[\\/])/).map((part, index) => (
    <Fragment key={index}>
      {index > 0 && <wbr />}
      {part}
    </Fragment>
  ));
}
