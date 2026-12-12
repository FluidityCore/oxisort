import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { Database, GameSettings_Serialize } from "@/bindings";
import { DatabaseSourceRow } from "@/components/settings/DatabaseSourceRow";
import { NoVersionWarningRow } from "@/components/settings/NoVersionWarningRow";
import { Button } from "@/components/ui/button";
import { useCatalogUpdate } from "@/hooks/useCatalog";
import { describeCatalog } from "@/lib/catalog";
import { shownDatabases, sourceOf } from "@/lib/databases";

type Props = {
  gameId: string;
  saved: GameSettings_Serialize;
  /** The databases the game has its own source for (`GameInfo.databases`). */
  offered: Database[];
};

/** Downloads the Workshop database, which names mods that aren't installed. */
function CatalogRow({ gameId }: { gameId: string }) {
  const { t } = useTranslation();
  const { status, loaded, updating, update } = useCatalogUpdate(gameId);
  return (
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
  );
}

/** Where each database comes from and how to download them. */
export function DatabasesSection({ gameId, saved, offered }: Props) {
  const { t } = useTranslation();
  const shown = shownDatabases(offered, saved);
  return (
    <section aria-labelledby="settings-databases" className="flex flex-col gap-3">
      <h3 id="settings-databases" className="text-sm font-medium">
        {t("settings.databases.title")}
      </h3>
      {shown.length === 0 && (
        <p className="text-sm text-muted-foreground">{t("settings.databases.noneForGame")}</p>
      )}
      {shown.includes("catalog") && (
        <>
          <p className="text-sm text-muted-foreground">{t("settings.databases.description")}</p>
          <CatalogRow gameId={gameId} />
        </>
      )}
      {shown.includes("no_version_warning") && <NoVersionWarningRow gameId={gameId} />}
      {shown.map((database) => (
        <DatabaseSourceRow
          key={database}
          gameId={gameId}
          database={database}
          saved={sourceOf(saved, database)}
        />
      ))}
    </section>
  );
}
