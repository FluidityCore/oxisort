import { expect, test } from "@playwright/test";

import {
  EMPTY_STATS,
  addStats,
  classify,
  clockTime,
  compileRules,
  embeddedTime,
  exportText,
  filterLines,
  splitLog,
  stepError,
  type LogFilter,
} from "./logLines";

const MATCHER = compileRules({
  known_issues: [],
  key_conflicts: ["key binding conflict"],
  mod_problems: ["could not resolve cross-reference"],
});
const classified = (text: string) => classify(text, MATCHER);
const ALL: LogFilter = { kind: "all", search: "", mod: [] };

const LINES = [
  "Loading mod Alpha",
  "Warning: texture is not a power of two",
  "NullReferenceException in Alpha",
  "Error: something else",
  "Key binding conflict: A and B",
  "Could not resolve cross-reference to Beta",
].map(classified);

test("a line is an error, a warning or info, and an exception counts as an error", () => {
  expect(LINES.map((line) => line.level)).toEqual([
    "info",
    "warning",
    "error",
    "error",
    "info",
    "info",
  ]);
  expect(LINES[2]?.exception).toBe(true);
  expect(LINES[3]?.exception).toBe(false);
});

test("the game's own patterns tell key conflicts and mod problems", () => {
  expect(LINES.map((line) => line.keyConflict)).toEqual([false, false, false, false, true, false]);
  expect(LINES.map((line) => line.modProblem)).toEqual([false, false, false, false, false, true]);
});

test("the statistics count each kind", () => {
  expect(addStats(EMPTY_STATS, LINES)).toEqual({
    info: 3,
    warning: 1,
    error: 2,
    exception: 1,
    keyConflict: 1,
    modProblem: 1,
  });
});

test("the kind filter keeps only that kind", () => {
  const texts = (kind: LogFilter["kind"]) =>
    filterLines(LINES, { ...ALL, kind }).map((line) => line.text);
  expect(texts("all")).toHaveLength(6);
  expect(texts("error")).toEqual([LINES[2]?.text, LINES[3]?.text]);
  expect(texts("exception")).toEqual([LINES[2]?.text]);
  expect(texts("keyConflict")).toEqual([LINES[4]?.text]);
});

test("the search ignores case and combines with the mod filter", () => {
  expect(filterLines(LINES, { ...ALL, search: "TEXTURE" })).toHaveLength(1);
  expect(filterLines(LINES, { ...ALL, mod: ["alpha"] })).toHaveLength(2);
  expect(filterLines(LINES, { kind: "error", search: "null", mod: ["alpha"] })).toHaveLength(1);
});

test("stepping goes to the next and previous error, going round", () => {
  expect(stepError(LINES, null, 1)).toBe(2);
  expect(stepError(LINES, 2, 1)).toBe(3);
  expect(stepError(LINES, 3, 1)).toBe(2);
  expect(stepError(LINES, null, -1)).toBe(3);
  expect(stepError(LINES, 2, -1)).toBe(3);
  expect(stepError(LINES.slice(0, 2), null, 1)).toBeNull();
  expect(stepError([], null, 1)).toBeNull();
});

test("splitting a log drops the empty line a final newline leaves", () => {
  expect(splitLog("a\r\nb\n")).toEqual(["a", "b"]);
  expect(splitLog("")).toEqual([]);
});

test("a line keeps the clock time it carries, or the time it arrived while following", () => {
  expect(embeddedTime("[12:34:56] [HugsLib] loaded")).toBe("12:34:56");
  expect(embeddedTime("09:05:01.123 Autosaving")).toBe("09:05:01");
  expect(embeddedTime("Autosaving... (game tick 1240)")).toBeNull();
  expect(embeddedTime("ratio 1:2:3x")).toBeNull();
  const arrived = new Date(2026, 9, 30, 7, 3, 9);
  expect(classify("Loading mod Harmony", MATCHER).time).toBeNull();
  expect(classify("Loading mod Harmony", MATCHER, arrived).time).toBe("07:03:09");
  expect(classify("[12:00:00] line", MATCHER, arrived).time).toBe("12:00:00");
  expect(clockTime(arrived)).toBe("07:03:09");
});

test("exported lines get their time in front only when asked and not already in the text", () => {
  const arrived = new Date(2026, 9, 30, 7, 3, 9);
  const lines = [
    classify("Loading mod Harmony", MATCHER, arrived),
    classify("[12:00:00] own time", MATCHER),
    classify("no time", MATCHER),
  ];
  expect(exportText(lines, false)).toBe("Loading mod Harmony\n[12:00:00] own time\nno time\n");
  expect(exportText(lines, true)).toBe(
    "[07:03:09] Loading mod Harmony\n[12:00:00] own time\nno time\n",
  );
});

test("a game that marks levels itself replaces the generic words", () => {
  const zomboid = compileRules({
    known_issues: [],
    key_conflicts: [],
    mod_problems: [],
    error_level: String.raw`^ERROR\s*:`,
    warning_level: String.raw`^WARN\s*:`,
  });
  const levels = [
    'WARN : Lua          f:0 at test.lua> require("x") failed',
    "LOG  : General      f:0> fmod: result: No errors.",
    "ERROR: General      f:0 at Test > broken",
  ].map((line) => classify(line, zomboid).level);
  expect(levels).toEqual(["warning", "info", "error"]);
});
