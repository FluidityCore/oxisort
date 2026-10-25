import type { ModsById } from "@/lib/types";

/**
 * A readable report of a mod list: a header with the total, then one line per mod
 * as "Name - url" (no url when it has none). Ids that aren't installed show by id.
 */
export function buildListReport(active: string[], missing: string[], mods: ModsById): string {
  const lines = active.map((id) => {
    const mod = mods[id];
    if (!mod) return `${id} (not installed)`;
    return mod.url ? `${mod.name} - ${mod.url}` : mod.name;
  });
  lines.push(...missing.map((id) => `${id} (not installed)`));
  return [`Mod list: ${lines.length} mods`, ...lines].join("\n");
}
