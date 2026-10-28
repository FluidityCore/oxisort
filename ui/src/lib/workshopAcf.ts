import type { AcfEntry_Serialize } from "@/bindings";
import { formatBytes } from "@/lib/modDetails";
import type { Mod, ModsById } from "@/lib/types";

export type AcfEntry = AcfEntry_Serialize;

export type AcfColumn = "id" | "mod" | "source" | "updated" | "touched" | "size" | "active";

export const ACF_COLUMNS: AcfColumn[] = [
  "id",
  "mod",
  "source",
  "updated",
  "touched",
  "size",
  "active",
];

/** What each column's search text, per column, has to appear in. */
export type AcfFilters = Partial<Record<AcfColumn, string>>;

/** How cells are written, so the search matches what the user reads. */
export type CellFormat = { locale: string; yes: string; no: string };

export function rowKey(entry: AcfEntry): string {
  return `${entry.source}:${entry.workshop_id}`;
}

function dateText(seconds: number | null, locale: string): string {
  return seconds === null ? "" : new Date(seconds * 1000).toLocaleString(locale);
}

export function cellText(entry: AcfEntry, column: AcfColumn, format: CellFormat): string {
  switch (column) {
    case "id":
      return entry.workshop_id;
    case "mod":
      return entry.mod_name ?? "";
    case "source":
      return entry.source === "Steam" ? "Steam" : "SteamCMD";
    case "updated":
      return dateText(entry.time_updated, format.locale);
    case "touched":
      return dateText(entry.time_touched, format.locale);
    case "size":
      return entry.size === null ? "" : formatBytes(entry.size);
    case "active":
      return entry.active ? format.yes : format.no;
  }
}

/** The entries whose every searched column contains its text, ignoring case. */
export function filterEntries(
  entries: AcfEntry[],
  filters: AcfFilters,
  format: CellFormat,
): AcfEntry[] {
  const searched = ACF_COLUMNS.flatMap((column) => {
    const text = filters[column]?.trim().toLowerCase();
    return text ? [{ column, text }] : [];
  });
  return entries.filter((entry) =>
    searched.every(({ column, text }) =>
      cellText(entry, column, format).toLowerCase().includes(text),
    ),
  );
}

/** The installed mods of the entries, by how they are removed: Steam's are unsubscribed from, SteamCMD's deleted. */
export function removable(entries: AcfEntry[]): { unsubscribe: string[]; remove: string[] } {
  const unsubscribe = new Set<string>();
  const remove = new Set<string>();
  for (const entry of entries) {
    if (entry.mod_id === null) continue;
    (entry.source === "Steam" ? unsubscribe : remove).add(entry.mod_id);
  }
  return { unsubscribe: [...unsubscribe], remove: [...remove] };
}

/** The scanned mods by id; for an id installed twice, the first copy, as everywhere else. */
export function modsById(mods: Mod[]): ModsById {
  const byId: ModsById = {};
  for (const found of mods) byId[found.id.id] ??= found;
  return byId;
}
