import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { useNoVersionWarning } from "@/hooks/useNoVersionWarning";

/** Downloads the list of mods whose version warning is false. */
export function NoVersionWarningRow({ gameId }: { gameId: string }) {
  const { t, i18n } = useTranslation();
  const { info, loaded, updating, update } = useNoVersionWarning(gameId);
  const status = !loaded
    ? t("settings.databases.checking")
    : info
      ? t("settings.databases.noVersionWarning.summary", {
          count: info.count,
          date: new Date(info.downloaded_at * 1000).toLocaleDateString(i18n.language),
        })
      : t("settings.databases.noVersionWarning.none");
  return (
    <div className="flex flex-wrap items-center justify-between gap-2">
      <p className="text-sm" data-testid="no-version-warning-status">
        {t("settings.databases.noVersionWarning.status", { status })}
      </p>
      <Button variant="outline" onClick={() => void update()} disabled={!loaded || updating}>
        {updating && <LoaderCircle className="animate-spin" />}
        {info
          ? t("settings.databases.noVersionWarning.update")
          : t("settings.databases.noVersionWarning.download")}
      </Button>
    </div>
  );
}
