import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { NoVersionWarningRow } from "@/components/settings/NoVersionWarningRow";
import { Button } from "@/components/ui/button";
import { useCatalogUpdate } from "@/hooks/useCatalog";
import { describeCatalog } from "@/lib/catalog";

/** Downloads the Workshop database, which names mods that aren't installed. */
export function DatabasesSection({ gameId }: { gameId: string }) {
  const { t } = useTranslation();
  const { status, loaded, updating, update } = useCatalogUpdate(gameId);
  return (
    <section aria-labelledby="settings-databases" className="flex flex-col gap-2">
      <h3 id="settings-databases" className="text-sm font-medium">
        {t("settings.databases.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("settings.databases.description")}</p>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-sm" data-testid="catalog-status">
          {t("settings.databases.status", {
            status: loaded ? describeCatalog(status) : t("settings.databases.checking"),
          })}
        </p>
        <Button variant="outline" onClick={() => void update()} disabled={!loaded || updating}>
          {updating && <LoaderCircle className="animate-spin" />}
          {status ? t("settings.databases.update") : t("settings.databases.download")}
        </Button>
      </div>
      <NoVersionWarningRow gameId={gameId} />
    </section>
  );
}
