import { expect, test } from "@playwright/test";

import { collectEntries, groupEntries } from "./logEntries";
import { classify, compileRules } from "./logLines";
import {
  bookmarkedEntries,
  entryAtLine,
  indexEntryLines,
  minimapMarks,
  nearestMark,
  stepEntryId,
} from "./logNavigation";
import { entryRows, revealEntryLine, type LogExpansion } from "./logRows";

const MATCHER = compileRules({
  key_conflicts: [],
  mod_problems: [],
  known_issues: [],
  error_level: null,
  warning_level: null,
});
const CLOSED: LogExpansion = { allTraces: false, traces: new Set(), groups: new Set() };
const source = (...lines: string[]) => collectEntries(lines.map((text) => classify(text, MATCHER)));

test("minimap positions follow the displayed virtual rows, including expanded traces", () => {
  const entries = source("Error A", "  at First.Run()", "Warning A", "Info");
  const closed = minimapMarks(entryRows(entries, CLOSED), new Set([4]), new Set());
  expect(closed.map(({ position, tone }) => [position, tone])).toEqual([
    [0, "error"],
    [0.5, "warning"],
    [1, "accent"],
  ]);
  const expanded = minimapMarks(
    entryRows(entries, { ...CLOSED, allTraces: true }),
    new Set(),
    new Set([3]),
  );
  expect(expanded.filter(({ tone }) => tone === "warning")[0]?.position).toBeCloseTo(2 / 3);
  expect(nearestMark(expanded, 0.7)?.entryId).toBe(3);
  expect(nearestMark([], 0.5)).toBeNull();
});

test("empty and single-row minimaps are finite, and large logs have bounded marks", () => {
  expect(minimapMarks([], new Set(), new Set())).toEqual([]);
  const row = entryRows(source("Exception: failed"), CLOSED)[0];
  if (!row) throw new Error("missing fixture row");
  expect(minimapMarks([row], new Set(), new Set())[0]?.position).toBe(0);
  const rows = Array.from({ length: 400_000 }, (_, index) => ({ ...row, entryId: index + 1 }));
  const marks = minimapMarks(rows, new Set(), new Set());
  expect(marks.length).toBeLessThanOrEqual(512);
  expect(marks[0]?.position).toBe(0);
  expect(marks.at(-1)?.position).toBe(1);
});

test("go to original line finds interleaved grouped occurrences and opens the required trace", () => {
  const grouped = groupEntries(
    source("Error A", "  at First.Run()", "Info", "Error A", "  at Second.Run()"),
  );
  const index = indexEntryLines(grouped);
  const target = entryAtLine(index, 5);
  expect(target?.entry.id).toBe(1);
  expect(entryAtLine(index, 3)?.entry.id).toBe(3);
  if (!target) throw new Error("missing fixture target");
  const expansion = revealEntryLine(CLOSED, target.entry, 5);
  expect(expansion.groups.has(1)).toBe(true);
  expect(expansion.traces.has("1:4")).toBe(true);
  expect(entryRows(grouped, expansion).find(({ number }) => number === 5)?.line.text).toContain(
    "Second.Run",
  );
  expect(CLOSED.groups.size).toBe(0);
  expect(entryAtLine(index, 0)).toBeNull();
  expect(entryAtLine(index, 6)).toBeNull();
  expect(entryAtLine(index, 1.5)).toBeNull();
});

test("revealing a trace overrides an individual collapse when all traces are open", () => {
  const entry = source("Error A", "  at First.Run()")[0];
  if (!entry) throw new Error("missing fixture entry");
  const expansion = revealEntryLine(
    { allTraces: true, traces: new Set(["1:1"]), groups: new Set() },
    entry,
    2,
  );
  expect(expansion.traces.has("1:1")).toBe(false);
  expect(entryRows([entry], expansion).map(({ number }) => number)).toEqual([1, 2]);
});

test("truncated and live-trimmed logs retain original line identities and grouped bookmarks", () => {
  const entries = collectEntries(
    ["Error A", "Info", "Error A"].map((text) => classify(text, MATCHER)),
    120_001,
  );
  expect(entries.map(({ id }) => id)).toEqual([120_001, 120_002, 120_003]);
  expect(entryAtLine(indexEntryLines(entries), 1)).toBeNull();
  const grouped = groupEntries(entries);
  expect(entryAtLine(indexEntryLines(grouped), 120_003)?.entry.id).toBe(120_001);
  expect([...bookmarkedEntries(grouped, new Set([120_003]))]).toEqual([120_001]);
  expect([...bookmarkedEntries(entries, new Set([120_003]))]).toEqual([120_003]);
});

test("error and bookmark navigation starts from the selected entry even if it is not a target", () => {
  const ids = [2, 7, 11];
  expect(stepEntryId(ids, 5, 1)).toBe(7);
  expect(stepEntryId(ids, 5, -1)).toBe(2);
  expect(stepEntryId(ids, 7, 1)).toBe(11);
  expect(stepEntryId(ids, 7, -1)).toBe(2);
  expect(stepEntryId(ids, 11, 1)).toBe(2);
  expect(stepEntryId(ids, 2, -1)).toBe(11);
  expect(stepEntryId(ids, null, 1)).toBe(2);
  expect(stepEntryId(ids, null, -1)).toBe(11);
  expect(stepEntryId([], 5, 1)).toBeNull();
});
