import { expect, test } from "@playwright/test";

import { shownDatabases, type DatabaseSources } from "./databases";

const DEFAULTS: DatabaseSources = {
  community_rules_source: { kind: "default" },
  catalog_source: { kind: "default" },
  replacements_source: { kind: "default" },
  no_version_warning_source: { kind: "default" },
};

test("every database the game offers is shown, in the usual order", () => {
  const offered = ["no_version_warning", "catalog", "replacements", "community_rules"] as const;
  expect(shownDatabases([...offered], DEFAULTS)).toEqual([
    "community_rules",
    "catalog",
    "replacements",
    "no_version_warning",
  ]);
});

test("a database the game doesn't offer is hidden unless the user gave it a source", () => {
  expect(shownDatabases([], DEFAULTS)).toEqual([]);
  const sources: DatabaseSources = {
    ...DEFAULTS,
    catalog_source: { kind: "url", value: "https://example.com/db.json" },
    replacements_source: { kind: "file", value: "C:/db.json.gz" },
  };
  expect(shownDatabases([], sources)).toEqual(["catalog", "replacements"]);
});
