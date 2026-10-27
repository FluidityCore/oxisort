import type { Mod } from "@/lib/types";

const UNITS = ["B", "KB", "MB", "GB", "TB"];

/** `12.3 MB`: binary units, one decimal from KB up. */
export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return unit === 0 ? `${value} B` : `${value.toFixed(1)} ${UNITS[unit]}`;
}

/** `package_id` becomes `Package id`. */
export function humanize(key: string): string {
  const words = key.replace(/[_-]+/g, " ").trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

export type ExtraField = { label: string; value: string };

/** Every non-empty string or number in `mod.extra`, labelled, in the order the game adapter wrote them. */
export function extraFields(extra: Mod["extra"]): ExtraField[] {
  if (extra === null || typeof extra !== "object" || Array.isArray(extra)) return [];
  const fields: ExtraField[] = [];
  for (const [key, value] of Object.entries(extra)) {
    if (typeof value === "number" || (typeof value === "string" && value !== "")) {
      fields.push({ label: humanize(key), value: String(value) });
    }
  }
  return fields;
}

/** A time in seconds since the Unix epoch, as date and time in the interface language. */
export function formatModified(seconds: number, language: string): string {
  return new Date(seconds * 1000).toLocaleString(language);
}
