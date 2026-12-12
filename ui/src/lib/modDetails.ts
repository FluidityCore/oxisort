import { t } from "i18next";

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

/** `mod.extra` fields with a label in every language; the rest show their key humanized. */
const LABELLED_FIELDS = [
  "workshop_id",
  "version_dir",
  "builds",
  "maps",
  "version_min",
  "version_max",
  "java_jar",
] as const;
type LabelledField = (typeof LABELLED_FIELDS)[number];

function isLabelled(key: string): key is LabelledField {
  return LABELLED_FIELDS.some((known) => known === key);
}

/**
 * A field's value as text, or "" to leave it out: strings, numbers and, for labelled fields,
 * lists of them. Other lists can be data for the adapter's own checks.
 */
function fieldText(key: string, value: unknown): string {
  if (typeof value === "string" || typeof value === "number") return String(value);
  if (!Array.isArray(value) || !isLabelled(key)) return "";
  const items: unknown[] = value;
  return items.filter((item) => typeof item === "string" || typeof item === "number").join(", ");
}

/** Every field of `mod.extra` that has text, labelled, in the order the game adapter wrote them. */
export function extraFields(extra: Mod["extra"]): ExtraField[] {
  if (extra === null || typeof extra !== "object" || Array.isArray(extra)) return [];
  const fields: ExtraField[] = [];
  for (const [key, value] of Object.entries(extra)) {
    const text = fieldText(key, value);
    if (text === "") continue;
    fields.push({ label: isLabelled(key) ? t(`mods.extra.${key}`) : humanize(key), value: text });
  }
  return fields;
}

/** A time in seconds since the Unix epoch, as date and time in the interface language. */
export function formatModified(seconds: number, language: string): string {
  return new Date(seconds * 1000).toLocaleString(language);
}
