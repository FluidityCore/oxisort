import type { Issue, ModsById } from "@/lib/types";

/** A dependency that isn't installed, with the mods that require it. */
export type MissingDependency = { id: string; requiredBy: string[] };

/** One entry per missing dependency id, in the order the issues name them. */
export function missingDependencies(issues: Issue[], mods: ModsById): MissingDependency[] {
  const byId = new Map<string, Set<string>>();
  for (const issue of issues) {
    if (typeof issue.kind !== "object" || issue.kind.MissingDependency.installed) continue;
    const name = mods[issue.mod_id.id]?.name ?? issue.mod_id.id;
    for (const id of issue.related) {
      const requiredBy = byId.get(id) ?? new Set<string>();
      byId.set(id, requiredBy.add(name));
    }
  }
  return [...byId].map(([id, requiredBy]) => ({ id, requiredBy: [...requiredBy] }));
}
