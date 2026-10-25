import type { Issue, ModsById } from "@/lib/types";

/** A dependency that isn't installed, with the mods that require it. */
export type MissingDependency = { id: string; requiredBy: string[] };

/** Whether some issue is a dependency that is installed but not active. */
export function hasInactiveDependencies(issues: Issue[]): boolean {
  return issues.some(
    (issue) => typeof issue.kind === "object" && issue.kind.MissingDependency.installed,
  );
}

/**
 * One entry per missing dependency id, in the order the issues name them.
 * Ids in `alreadyMissing` (missing active mods) are left out: they're listed,
 * and counted, as missing mods already.
 */
export function missingDependencies(
  issues: Issue[],
  mods: ModsById,
  alreadyMissing: string[],
): MissingDependency[] {
  const byId = new Map<string, Set<string>>();
  for (const issue of issues) {
    if (typeof issue.kind !== "object" || issue.kind.MissingDependency.installed) continue;
    const name = mods[issue.mod_id.id]?.name ?? issue.mod_id.id;
    for (const id of issue.related.filter((related) => !alreadyMissing.includes(related))) {
      const requiredBy = byId.get(id) ?? new Set<string>();
      byId.set(id, requiredBy.add(name));
    }
  }
  return [...byId].map(([id, requiredBy]) => ({ id, requiredBy: [...requiredBy] }));
}
