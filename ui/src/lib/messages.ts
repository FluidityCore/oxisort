import type { CatalogEntries } from "@/lib/catalog";
import type { CommandError, Issue, ModsById } from "@/lib/types";

export const NO_ACTIVE_LIST =
  "The game hasn't created its active mod list yet. Launch the game once to enable saving.";

export function describeError(error: CommandError): string {
  switch (error.kind) {
    case "GameNotFound":
      return `Game not found: ${error.detail}`;
    case "UnknownGame":
      return `Unsupported game: ${error.detail}`;
    case "NotScanned":
      return "Mods haven't been scanned yet.";
    case "UnknownMod":
      return `Mod not found: ${error.detail}`;
    case "Unavailable":
      return `Not available: ${error.detail}`;
    case "Cycle":
      return `Dependency cycles: ${error.detail.map((cycle) => cycle.join(" → ")).join("; ")}`;
    case "NoActiveList":
      return NO_ACTIVE_LIST;
    case "File":
      return error.detail;
    case "AlreadyRunning":
      return "The game is already running.";
    case "Network":
      return `Download failed: ${error.detail}`;
    case "Internal":
      return `Unexpected error: ${error.detail}`;
  }
}

function names(ids: string[], mods: ModsById, catalog: CatalogEntries): string {
  return ids.map((id) => mods[id]?.name ?? catalog[id]?.name ?? id).join(", ");
}

/** `catalog` names the related mods that aren't installed. */
export function describeIssue(issue: Issue, mods: ModsById, catalog: CatalogEntries = {}): string {
  const related = names(issue.related, mods, catalog);
  const kind = issue.kind;
  if (typeof kind === "object") {
    const where = kind.MissingDependency.installed ? "installed but inactive" : "not installed";
    return `Requires ${related} (${where})`;
  }
  switch (kind) {
    case "Incompatible":
      return `Incompatible with ${related}`;
    case "Duplicate":
      return `Installed ${issue.related.length} times`;
    case "UnsupportedVersion":
      return `Doesn't declare support for game version ${issue.related.join(", ")}`;
    case "OrderViolation":
      return `Should load after ${related}`;
  }
}

export function groupIssues(issues: Issue[]): Record<string, Issue[]> {
  const grouped: Record<string, Issue[]> = {};
  for (const issue of issues) {
    (grouped[issue.mod_id.id] ??= []).push(issue);
  }
  return grouped;
}
