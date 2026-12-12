import type { LogEntry } from "./logEntries";
import type { StatsById } from "./modSort";
import { errorUpdate, type ErrorUpdate } from "./recentUpdates";

/** A mod a log entry can name: by id, by name, by name without spaces, or by its folder. */
export type LogMod = { id: string; name: string; path?: string };
export type ModErrors = LogMod & { errors: number; installed: boolean };
export type UpdatedModErrors = ModErrors & { update?: ErrorUpdate };

/** Suspects first, preserving attribution order within each group without mutating the input. */
export function prioritizeUpdatedErrors(
  errors: readonly ModErrors[],
  stats: StatsById | null,
  days: number,
  lastSave: number | null,
  now: number,
): UpdatedModErrors[] {
  return errors
    .map((mod) => ({
      ...mod,
      update:
        mod.installed && mod.errors > 0
          ? errorUpdate(stats?.[mod.id], days, lastSave, now)
          : undefined,
    }))
    .sort((a, b) => Number(!!b.update) - Number(!!a.update));
}
type ModIndex = {
  aliases: Map<string, LogMod[]>;
  pattern: RegExp | null;
  folders: [string, LogMod][];
  /** The game's global patterns for paths whose `folder` group ends a mod's folder path. */
  modFolders: RegExp[];
};

/** `text` with `/` for `\`, lowercase and without a final `/`, so a folder matches however the log writes it. */
function folderKey(text: string): string {
  return text.replaceAll("\\", "/").replace(/\/+$/, "").toLowerCase();
}

const WORD_CHAR = /[\p{L}\p{N}_]/u;

/** Whether `text` has `word` with no letter, digit or `_` right before or after it. */
function containsWord(text: string, word: string): boolean {
  for (let at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + 1)) {
    const before = text[at - 1] ?? "";
    const after = text[at + word.length] ?? "";
    if (!WORD_CHAR.test(before) && !WORD_CHAR.test(after)) return true;
  }
  return false;
}

/** The ends of mod folders the game's `patterns` find in `paths`, e.g. `modules/test` in `../../modules/test/bin`. */
function relativeFolders(paths: string, patterns: RegExp[]): string[] {
  return patterns.flatMap((pattern) =>
    [...paths.matchAll(pattern)].flatMap((match) =>
      match.groups?.folder ? [folderKey(match.groups.folder)] : [],
    ),
  );
}

/** Whether `folder` is `tail` or ends with `/` and `tail`. */
function endsWithFolder(folder: string, tail: string): boolean {
  return folder === tail || folder.endsWith(`/${tail}`);
}

function aliasesFor(mod: LogMod): string[] {
  return [
    ...new Set([mod.id, mod.name, mod.name.replace(/\s+/g, "")].map((text) => text.toLowerCase())),
  ];
}

export function indexLogMods(mods: LogMod[], modFolders: RegExp[] = []): ModIndex {
  const aliases = new Map<string, LogMod[]>();
  for (const mod of mods)
    for (const alias of aliasesFor(mod)) {
      if (alias) aliases.set(alias, [...(aliases.get(alias) ?? []), mod]);
    }
  const escaped = [...aliases.keys()]
    .sort((a, b) => b.length - a.length)
    .map((alias) => alias.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  const pattern = escaped.length
    ? new RegExp(`(?<![\\p{L}\\p{N}_])(?:${escaped.join("|")})(?![\\p{L}\\p{N}_])`, "giu")
    : null;
  const folders = mods
    .map((mod): [string, LogMod] => [folderKey(mod.path ?? ""), mod])
    .filter(([folder]) => folder);
  return { aliases, pattern, folders, modFolders };
}

function entryMods(entry: LogEntry, index: ModIndex): Map<string, LogMod> {
  const found = new Map<string, LogMod>();
  for (const match of entry.lower.matchAll(index.pattern ?? /$^/g)) {
    for (const mod of index.aliases.get(match[0]) ?? []) found.set(mod.id, mod);
  }
  const paths = folderKey(entry.lower);
  const tails = relativeFolders(paths, index.modFolders);
  for (const [folder, mod] of index.folders) {
    const named = containsWord(paths, folder) || tails.some((tail) => endsWithFolder(folder, tail));
    if (!found.has(mod.id) && named) found.set(mod.id, mod);
  }
  const label = /^(?:\[\d{1,2}:\d{2}:\d{2}(?:[.,]\d+)?\]\s*)?\[([^\]]+)\]/.exec(entry.text)?.[1];
  if (label && !/^(?:\d{1,2}:\d{2}:\d{2}(?:[.,]\d+)?|0x[\da-f]+)$/i.test(label)) {
    const known = index.aliases.get(label.toLowerCase());
    if (known) for (const mod of known) found.set(mod.id, mod);
    else
      found.set(`label:${label.toLowerCase()}`, {
        id: `label:${label.toLowerCase()}`,
        name: label,
      });
  }
  return found;
}

/** Attribution is computed for all entries once, before any view filter or grouping. */
export function attributeEntries(
  entries: LogEntry[],
  index: ModIndex,
): { entries: LogEntry[]; errors: ModErrors[] } {
  const counts = new Map<string, ModErrors>();
  const attributed = entries.map((entry) => {
    const mods = entryMods(entry, index);
    if (entry.level === "error")
      for (const mod of mods.values()) {
        const count = counts.get(mod.id) ?? {
          ...mod,
          errors: 0,
          installed: !mod.id.startsWith("label:"),
        };
        count.errors += entry.occurrences.length;
        counts.set(mod.id, count);
      }
    return { ...entry, modIds: [...mods.keys()] };
  });
  return {
    entries: attributed,
    errors: [...counts.values()].sort(
      (a, b) => b.errors - a.errors || a.name.localeCompare(b.name),
    ),
  };
}
