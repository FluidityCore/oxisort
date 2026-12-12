import type { Database, DatabaseSource, GameSettings_Serialize } from "@/bindings";

/** Where a game's settings say each database comes from. */
export type DatabaseSources = Pick<
  GameSettings_Serialize,
  "community_rules_source" | "catalog_source" | "replacements_source" | "no_version_warning_source"
>;

const DATABASES: Database[] = ["community_rules", "catalog", "replacements", "no_version_warning"];

export function sourceOf(settings: DatabaseSources, database: Database): DatabaseSource {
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

/**
 * The databases Settings shows: the ones the game `offered` a source for, and any
 * other the user gave a source of their own. The rest have nowhere to download from.
 */
export function shownDatabases(offered: Database[], settings: DatabaseSources): Database[] {
  return DATABASES.filter(
    (database) => offered.includes(database) || sourceOf(settings, database).kind !== "default",
  );
}
