import type { CommandError, Issue, ModsById } from "@/lib/types";

export function describeError(error: CommandError): string {
  switch (error.kind) {
    case "GameNotFound":
      return `Game not found: ${error.detail}`;
    case "UnknownGame":
      return `Unsupported game: ${error.detail}`;
    case "NotScanned":
      return "Mods haven't been scanned yet.";
    case "Cycle":
      return `Dependency cycles: ${error.detail.map((cycle) => cycle.join(" → ")).join("; ")}`;
    case "Internal":
      return `Unexpected error: ${error.detail}`;
  }
}

function names(ids: string[], mods: ModsById): string {
  return ids.map((id) => mods[id]?.name ?? id).join(", ");
}

export function describeIssue(issue: Issue, mods: ModsById): string {
  const related = names(issue.related, mods);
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
