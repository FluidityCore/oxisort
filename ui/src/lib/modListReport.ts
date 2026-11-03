import { t } from "i18next";
import type { ModsById } from "@/lib/types";

/**
 * A readable report of a mod list: a header with the total, then one line per mod
 * with its package id and optional URL. Ids that aren't installed show by id.
 */
export function buildListReport(active: string[], missing: string[], mods: ModsById): string {
  const lines = active.map((id) => {
    const mod = mods[id];
    if (!mod) return t("mods.report.notInstalled", { id });
    const extra = mod.extra;
    const listId =
      extra &&
      typeof extra === "object" &&
      !Array.isArray(extra) &&
      typeof extra.list_id === "string"
        ? extra.list_id
        : id;
    return `${mod.name}${mod.url ? ` - ${mod.url}` : ""} {packageid: ${listId}}`;
  });
  lines.push(...missing.map((id) => t("mods.report.notInstalled", { id })));
  return [t("mods.report.header", { count: lines.length }), ...lines].join("\n");
}
