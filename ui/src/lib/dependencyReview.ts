import { missingDependencies } from "@/lib/missing";
import type { Issue, ModsById } from "@/lib/types";

/** Whether a dependency is met, installed but inactive, or not installed. */
export type DependencyStatus = "satisfied" | "inactive" | "missing";

/** A mod the active list depends on, with the names of the mods that require it. */
export type DependencyRow = { id: string; status: DependencyStatus; requiredBy: string[] };

/** The names of the mods among `sources` that require `id`. */
function requiredBy(id: string, sources: string[], mods: ModsById): string[] {
  return sources.flatMap((source) => {
    const found = mods[source];
    return found?.requires.some((dep) => !dep.optional && dep.id === id) ? [found.name] : [];
  });
}

/** The ids the active mods require that are active too. */
function satisfiedIds(active: string[], mods: ModsById): string[] {
  const current = new Set(active);
  const ids = active
    .flatMap((id) => mods[id]?.requires ?? [])
    .filter((dep) => !dep.optional && current.has(dep.id))
    .map((dep) => dep.id);
  return [...new Set(ids)];
}

/**
 * Every dependency of the active list: the missing ones the validator reports,
 * the inactive ones to activate (`inactive` comes from the backend, already
 * following chains), and the ones already active.
 */
export function reviewDependencies(
  active: string[],
  inactive: string[],
  issues: Issue[],
  mods: ModsById,
): DependencyRow[] {
  const sources = [...active, ...inactive];
  const missing = missingDependencies(issues, mods, []).map(
    ({ id, requiredBy }): DependencyRow => ({ id, status: "missing", requiredBy }),
  );
  const rows: Array<[string, DependencyStatus]> = [
    ...inactive.map((id): [string, DependencyStatus] => [id, "inactive"]),
    ...satisfiedIds(active, mods).map((id): [string, DependencyStatus] => [id, "satisfied"]),
  ];
  return [
    ...missing,
    ...rows.map(([id, status]) => ({ id, status, requiredBy: requiredBy(id, sources, mods) })),
  ];
}

/** Whether sorting should stop to ask: some dependency isn't met. */
export function needsReview(rows: DependencyRow[]): boolean {
  return rows.some(({ status }) => status !== "satisfied");
}
