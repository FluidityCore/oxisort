import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { Database, DatabaseSource, GameSettings_Serialize } from "@/bindings";
import { DatabaseSourceRow } from "@/components/settings/DatabaseSourceRow";
import { NoVersionWarningRow } from "@/components/settings/NoVersionWarningRow";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useCatalogUpdate } from "@/hooks/useCatalog";
import { useUpdateDatabasesOnStart } from "@/hooks/useDatabaseUpdate";
import { describeCatalog } from "@/lib/catalog";

type Props = { gameId: string; saved: GameSettings_Serialize };

const DATABASES: Database[] = ["community_rules", "catalog", "replacements", "no_version_warning"];

function sourceOf(settings: GameSettings_Serialize, database: Database): DatabaseSource {
  switch (database) {
    case "community_rules":
      return settings.community_rules_source;
    case "catalog":
      return settings.catalog_source;
    case "replacements":
      return settings.replacements_source;
    case "no_version_warning":
      return settings.no_version_warning_source;
  }
}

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

/** Where each database comes from, whether they update when the app starts, and how to download them. */
export function DatabasesSection({ gameId, saved }: Props) {
  const { t } = useTranslation();
  const onStart = useUpdateDatabasesOnStart();
  return (
    <section aria-labelledby="settings-databases" className="flex flex-col gap-3">
      <h3 id="settings-databases" className="text-sm font-medium">
        {t("settings.databases.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("settings.databases.description")}</p>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox
          checked={onStart.enabled}
          onCheckedChange={(next) => void onStart.save(next === true)}
        />
        {t("settings.databases.updateOnStart")}
      </label>
      <CatalogRow gameId={gameId} />
      <NoVersionWarningRow gameId={gameId} />
      {DATABASES.map((database) => (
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
