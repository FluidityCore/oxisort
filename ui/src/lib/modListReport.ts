import type { ModsById } from "@/lib/types";

/**
 * A readable report of a mod list: a header with the total, then one line per mod
 * with its package id and optional URL. Ids that aren't installed show by id.
 */
export function buildListReport(active: string[], missing: string[], mods: ModsById): string {
  const lines = active.map((id) => {
    const mod = mods[id];
    if (!mod) return `${id} (not installed)`;
    return `${mod.name}${mod.url ? ` - ${mod.url}` : ""} {packageid: ${id}}`;
  });
  lines.push(...missing.map((id) => `${id} (not installed)`));
  return [`Mod list: ${lines.length} mods`, ...lines].join("\n");
}
