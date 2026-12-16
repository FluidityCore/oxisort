import type { LogRules } from "@/bindings";

export type LogLevel = "error" | "warning" | "info";

/** What the filter can single out; `all` shows every line. */
export const LOG_KINDS = [
  "all",
  "info",
  "warning",
  "error",
  "exception",
  "keyConflict",
  "modProblem",
] as const;
export type LogKind = (typeof LOG_KINDS)[number];

/** A log line with what it is, worked out once when it arrives. */
export type LogLine = {
  text: string;
  /** Lowercase, so filtering never lowercases a big log again. */
  lower: string;
  level: LogLevel;
  exception: boolean;
  keyConflict: boolean;
  modProblem: boolean;
  knownIssues: string[];
  /** `HH:MM:SS`: the time the line itself carries, or when it arrived while following; else null. */
  time: string | null;
};

/** How many lines of each kind a log has. */
export type LogStats = Record<Exclude<LogKind, "all">, number>;

export const EMPTY_STATS: LogStats = {
  info: 0,
  warning: 0,
  error: 0,
  exception: 0,
  keyConflict: 0,
  modProblem: 0,
};

/** The game's own line patterns, compiled. */
export type LogMatcher = {
  keyConflicts: RegExp[];
  modProblems: RegExp[];
  knownIssues: { id: string; pattern: RegExp }[];
  /** The game's own level patterns; null keeps the generic words. */
  errorLevel: RegExp | null;
  warningLevel: RegExp | null;
  /** Paths whose `folder` group ends a mod's folder path, e.g. `..\..\Modules\<folder>\`. */
  modFolders: RegExp[];
};

// Generic patterns shared by Unity and .NET logs; no game-specific wording.
const EXCEPTION_PATTERN = /exception/i;
const ERROR_PATTERN = /exception|error/i;
const WARNING_PATTERN = /warning/i;

/** Compiles the patterns the game adapter gave for its own kinds of lines. */
export function compileRules(rules: LogRules): LogMatcher {
  const compile = (patterns: string[]) => patterns.map((pattern) => new RegExp(pattern, "i"));
  return {
    keyConflicts: compile(rules.key_conflicts),
    modProblems: compile(rules.mod_problems),
    knownIssues: rules.known_issues.map(({ id, pattern }) => ({
      id,
      pattern: new RegExp(pattern, "i"),
    })),
    errorLevel: rules.error_level ? new RegExp(rules.error_level, "i") : null,
    warningLevel: rules.warning_level ? new RegExp(rules.warning_level, "i") : null,
    modFolders: (rules.mod_folders ?? []).map((pattern) => new RegExp(pattern, "gi")),
  };
}

/** How a log line should be highlighted: errors win over warnings. The game's
 * own level patterns, when it has them, replace the generic words. */
export function logLevel(line: string, matcher?: LogMatcher): LogLevel {
  if ((matcher?.errorLevel ?? ERROR_PATTERN).test(line)) return "error";
  return (matcher?.warningLevel ?? WARNING_PATTERN).test(line) ? "warning" : "info";
}

// A clock time inside the line, as some mods write: `[12:34:56]`, `12:34:56.789 …`.
const EMBEDDED_TIME = /(?:^|[[\s(])(\d{1,2}:\d{2}:\d{2})(?=[\].,\s)]|$)/;

/** The clock time a log line carries in its own text, if any. */
export function embeddedTime(text: string): string | null {
  return EMBEDDED_TIME.exec(text)?.[1] ?? null;
}

/** `date` as `HH:MM:SS`, the same in every language. */
export function clockTime(date: Date): string {
  return [date.getHours(), date.getMinutes(), date.getSeconds()]
    .map((part) => String(part).padStart(2, "0"))
    .join(":");
}

/** Classifies a line; `arrived` is when it was read while following the log, if it was. */
export function classify(text: string, matcher: LogMatcher, arrived: Date | null = null): LogLine {
  return {
    text,
    lower: text.toLowerCase(),
    level: logLevel(text, matcher),
    exception: EXCEPTION_PATTERN.test(text),
    keyConflict: matcher.keyConflicts.some((pattern) => pattern.test(text)),
    modProblem: matcher.modProblems.some((pattern) => pattern.test(text)),
    knownIssues: matcher.knownIssues
      .filter(({ pattern }) => pattern.test(text))
      .map(({ id }) => id),
    time: embeddedTime(text) ?? (arrived ? clockTime(arrived) : null),
  };
}

/** The text a set of lines is saved or copied as, each line with its time first when asked. */
export function exportText(lines: LogLine[], withTimes: boolean): string {
  const text = lines.map((line) =>
    withTimes && line.time && !embeddedTime(line.text) ? `[${line.time}] ${line.text}` : line.text,
  );
  return `${text.join("\n")}\n`;
}

/** The lines of a log's text, without the empty one a final newline leaves. */
export function splitLog(text: string): string[] {
  const lines = text.split(/\r?\n/);
  if (lines[lines.length - 1] === "") lines.pop();
  return lines;
}

/** The kinds of `line`, for the statistics. */
function kindsOf(line: LogLine): Exclude<LogKind, "all">[] {
  const kinds: Exclude<LogKind, "all">[] = [line.level];
  if (line.exception) kinds.push("exception");
  if (line.keyConflict) kinds.push("keyConflict");
  if (line.modProblem) kinds.push("modProblem");
  return kinds;
}

/** `stats` with `lines` counted in. */
export function addStats(stats: LogStats, lines: LogLine[]): LogStats {
  const next = { ...stats };
  for (const line of lines) for (const kind of kindsOf(line)) next[kind] += 1;
  return next;
}

export function isKind(line: LogLine, kind: LogKind): boolean {
  return kind === "all" || kindsOf(line).includes(kind);
}

export type LogFilter = {
  kind: LogKind;
  /** Text a line must contain, any case; empty matches all. */
  search: string;
  /** Texts of which a line must contain one (a mod's name or id); empty matches all. */
  mod: string[];
};

/** The lines that pass the filter, in order. */
export function filterLines(lines: LogLine[], filter: LogFilter): LogLine[] {
  const search = filter.search.trim().toLowerCase();
  const mod = filter.mod.map((text) => text.toLowerCase());
  if (filter.kind === "all" && !search && mod.length === 0) return lines;
  return lines.filter(
    (line) =>
      isKind(line, filter.kind) &&
      (!search || line.lower.includes(search)) &&
      (mod.length === 0 || mod.some((text) => line.lower.includes(text))),
  );
}

/**
 * The index of the next (or previous) error in `lines` after `from`, going
 * round at the ends. `null` when there is none. `from` is `null` before any
 * error was visited.
 */
export function stepError(lines: LogLine[], from: number | null, step: 1 | -1): number | null {
  const count = lines.length;
  const start = from ?? (step === 1 ? -1 : count);
  for (let offset = 1; offset <= count; offset += 1) {
    const index = (((start + step * offset) % count) + count) % count;
    if (lines[index]?.level === "error") return index;
  }
  return null;
}
