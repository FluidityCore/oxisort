import { expect, test } from "@playwright/test";

import { collectEntries, groupEntries } from "./logEntries";
import { classify, compileRules } from "./logLines";
import { compileSearch, searchEntries, stepMatch } from "./logSearch";

const MATCHER = compileRules({
  key_conflicts: [],
  mod_problems: [],
  known_issues: [],
  error_level: null,
  warning_level: null,
});
const OPTIONS = { text: "error", caseSensitive: false, regex: false };
const source = (...lines: string[]) => collectEntries(lines.map((text) => classify(text, MATCHER)));

test("invalid regular expressions leave the log usable and expose an error", () => {
  const entries = source("Error A", "Info");
  expect(compileSearch({ ...OPTIONS, text: "[", regex: true }).invalid).toBe(true);
  const result = searchEntries(entries, { ...OPTIONS, text: "[", regex: true });
  expect(result.invalid).toBe(true);
  expect(result.entries).toBe(entries);
  expect(result.matches).toEqual([]);
});

test("literal search escapes metacharacters and respects case", () => {
  const entries = source("Error [A] error", "error [a]", "Error A");
  const result = searchEntries(entries, { ...OPTIONS, text: "[A]" });
  expect(result.entries.map(({ id }) => id)).toEqual([1, 2]);
  const sensitive = searchEntries(entries, { ...OPTIONS, text: "[A]", caseSensitive: true });
  expect(sensitive.entries.map(({ id }) => id)).toEqual([1]);
  expect(sensitive.ranges.get(1)).toEqual([{ start: 6, end: 9 }]);
});

test("counts every match in repeated entries and folded traces with original offsets", () => {
  const grouped = groupEntries(
    source("Error A Error", "  at Error.Run()", "Info", "Error A Error", "  at Error.Other()"),
  );
  const result = searchEntries(grouped, OPTIONS);
  expect(result.matches).toHaveLength(6);
  expect(result.matches.map(({ entryId, line }) => [entryId, line])).toEqual([
    [1, 1],
    [1, 1],
    [1, 2],
    [1, 4],
    [1, 4],
    [1, 5],
  ]);
  expect(result.ranges.get(1)).toEqual([
    { start: 0, end: 5 },
    { start: 8, end: 13 },
  ]);
  expect(result.entries).toHaveLength(1);
});

test("regex alternation, zero-width matches and navigation wrap without looping", () => {
  const entries = source("Alpha beta Alpha");
  expect(
    searchEntries(entries, { ...OPTIONS, text: "Alpha|beta", regex: true }).matches,
  ).toHaveLength(3);
  expect(
    searchEntries(entries, { ...OPTIONS, text: "(?=Alpha)", regex: true }).matches,
  ).toHaveLength(2);
  expect(stepMatch(3, null, 1)).toBe(0);
  expect(stepMatch(3, null, -1)).toBe(2);
  expect(stepMatch(3, 2, 1)).toBe(0);
  expect(stepMatch(3, 0, -1)).toBe(2);
  expect(stepMatch(0, null, 1)).toBeNull();
});

test("empty search retains every entry and has no navigation targets", () => {
  const entries = source("Error A", "Info");
  const result = searchEntries(entries, { ...OPTIONS, text: "" });
  expect(result.entries).toBe(entries);
  expect(result.matches).toEqual([]);
});
