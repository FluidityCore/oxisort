import { t } from "i18next";

import type { CatalogEntries } from "@/lib/catalog";
import type { CommandError, Issue, ModsById } from "@/lib/types";

/** Saving creates the game's active list, which it hasn't written yet. */
export function noActiveList(): string {
  return t("errors.noActiveList");
}

export function describeError(error: CommandError): string {
  switch (error.kind) {
    case "SteamNotRunning":
      return t("workshop.export.steamNotRunning");
    case "InvalidNotes":
      return t("toolbar.exchange.invalid", { detail: error.detail });
    case "NotesChanged":
      return t("toolbar.exchange.stale");
    case "GameNotFound":
      return t("errors.gameNotFound", { detail: error.detail });
    case "UnknownGame":
      return t("errors.unknownGame", { detail: error.detail });
    case "NotScanned":
      return t("errors.notScanned");
    case "UnknownMod":
      return t("errors.unknownMod", { detail: error.detail });
    case "Unavailable":
      return t("errors.unavailable", { detail: error.detail });
    case "Cycle":
      return t("errors.cycle", {
        cycles: error.detail.map((cycle) => cycle.join(" → ")).join("; "),
      });
    case "File":
      return error.detail;
    case "DamagedGameFile":
      return t("errors.damagedGameFile", { path: error.detail.path, detail: error.detail.message });
    case "ProbeModMissing":
      return t("errors.probeModMissing", { id: error.detail });
    case "AlreadyRunning":
      return t("errors.alreadyRunning");
    case "Network":
      return t("errors.network", { detail: error.detail });
    case "Internal":
      return t("errors.internal", { detail: error.detail });
  }
}

function names(ids: string[], mods: ModsById, catalog: CatalogEntries): string {
  return ids.map((id) => mods[id]?.name ?? catalog[id]?.name ?? id).join(", ");
}

/** `catalog` names the related mods that aren't installed. */
export function describeIssue(issue: Issue, mods: ModsById, catalog: CatalogEntries = {}): string {
  const related = names(issue.related, mods, catalog);
  const kind = issue.kind;
  if (typeof kind === "object" && kind.GameSpecific) {
    const { code } = kind.GameSpecific;
    const detail = issue.related.join(", ");
    // `{{detail}}` names every detail; `{{related.0}}`, `{{related.1}}`… one each.
    return t(`errors.issue.game.${code}`, {
      detail,
      related: issue.related,
      defaultValue: [code, detail].filter(Boolean).join(": "),
    });
  }
  if (typeof kind === "object" && kind.MissingDependency) {
    const where = kind.MissingDependency.installed
      ? t("errors.issue.installedInactive")
      : t("errors.issue.notInstalled");
    return t("errors.issue.requires", { mods: related, where });
  }
  switch (kind) {
    case "Incompatible":
      return t("errors.issue.incompatible", { mods: related });
    case "Duplicate":
      return t("errors.issue.duplicate", { count: issue.related.length });
    case "UnsupportedVersion": {
      // An error means the game itself refuses the mod (e.g. a version range that leaves it out).
      const key = issue.severity === "Error" ? "versionRejected" : "unsupportedVersion";
      return t(`errors.issue.${key}`, { versions: issue.related.join(", ") });
    }
    case "DependencyVersion":
      return t("errors.issue.dependencyVersion", {
        mods: names(issue.related.slice(0, 1), mods, catalog),
        required: issue.related[1],
        actual: issue.related[2],
      });
    case "OrderViolation":
      return t("errors.issue.orderViolation", { mods: related });
  }
}

export function groupIssues(issues: Issue[]): Record<string, Issue[]> {
  const grouped: Record<string, Issue[]> = {};
  for (const issue of issues) {
    (grouped[issue.mod_id.id] ??= []).push(issue);
  }
  return grouped;
}
