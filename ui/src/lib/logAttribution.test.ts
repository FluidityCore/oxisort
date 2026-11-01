import { expect, test } from "@playwright/test";

import { prioritizeUpdatedErrors, type ModErrors } from "./logAttribution";
import type { FolderStats } from "./types";

const NOW = 1_800_000_000;
const DAY = 24 * 60 * 60;

function mod(id: string, errors = 1, installed = true): ModErrors {
  return { id, name: id, errors, installed };
}

function stats(age: number, remote: number | null = null): FolderStats {
  return { size: 1, modified: NOW - age * DAY, remote_updated: remote };
}

test("recent erroring mods come first, preserving attribution order and the input", () => {
  const errors = [mod("old", 10), mod("fresh", 3), mod("unknown", 2), mod("local")];
  const result = prioritizeUpdatedErrors(
    errors,
    { old: stats(30), fresh: stats(30, NOW - 2 * DAY), local: stats(1) },
    7,
    null,
    NOW,
  );
  expect(result.map(({ id }) => id)).toEqual(["fresh", "local", "old", "unknown"]);
  expect(result[0].update).toEqual({ daysAgo: 2, afterLastSave: false, workshop: true });
  expect(result[1].update).toEqual({ daysAgo: 1, afterLastSave: false, workshop: false });
  expect(errors.map(({ id }) => id)).toEqual(["old", "fresh", "unknown", "local"]);
  expect(errors[1]).toEqual(mod("fresh", 3));
});

test("no recent error updates means no additional evidence, even with recent unrelated mods", () => {
  const result = prioritizeUpdatedErrors(
    [mod("old"), mod("unknown")],
    { old: stats(30, NOW - 30 * DAY), unrelated: stats(0) },
    7,
    null,
    NOW,
  );
  expect(result.map(({ id }) => id)).toEqual(["old", "unknown"]);
  expect(result.every(({ update }) => update === undefined)).toBe(true);
  expect(prioritizeUpdatedErrors([], { unrelated: stats(0) }, 7, null, NOW)).toEqual([]);
});

test("missing stats, dates and uninstalled labels cannot produce suspects", () => {
  const errors = [
    mod("missing"),
    mod("undated"),
    mod("label:unknown", 1, false),
    mod("no-errors", 0),
  ];
  const values = {
    undated: { size: 1, modified: null, remote_updated: null },
    "label:unknown": stats(0),
    "no-errors": stats(0),
  };
  expect(prioritizeUpdatedErrors(errors, null, 7, null, NOW).every((m) => !m.update)).toBe(true);
  expect(prioritizeUpdatedErrors(errors, values, 7, null, NOW).every((m) => !m.update)).toBe(true);
});

test("the configured recent window is inclusive and Workshop dates take precedence", () => {
  const errors = [mod("remote-old"), mod("boundary"), mod("outside")];
  const values = { "remote-old": stats(0, NOW - 30 * DAY), boundary: stats(3), outside: stats(4) };
  const result = prioritizeUpdatedErrors(errors, values, 3, null, NOW);
  expect(result.map(({ id }) => id)).toEqual(["boundary", "remote-old", "outside"]);
  expect(result[0].update?.daysAgo).toBe(3);
  expect(result.slice(1).every(({ update }) => !update)).toBe(true);
});

test("an update after the last save is a suspect even outside the recent window", () => {
  const result = prioritizeUpdatedErrors(
    [mod("before"), mod("after")],
    { before: stats(40), after: stats(20) },
    7,
    NOW - 30 * DAY,
    NOW,
  );
  expect(result.map(({ id }) => id)).toEqual(["after", "before"]);
  expect(result[0].update).toEqual({ daysAgo: 20, afterLastSave: true, workshop: false });
  expect(result[1].update).toBeUndefined();
});

test("recent updates remain suspects when the save is newer, and equal times are not after it", () => {
  const result = prioritizeUpdatedErrors(
    [mod("recent"), mod("equal")],
    { recent: stats(2), equal: stats(20) },
    7,
    NOW - 20 * DAY,
    NOW,
  );
  expect(result[0].update?.afterLastSave).toBe(true);
  expect(result[1].update).toBeUndefined();
  const newerSave = prioritizeUpdatedErrors([mod("recent")], { recent: stats(2) }, 7, NOW, NOW);
  expect(newerSave[0].update?.afterLastSave).toBe(false);
});
