import { expect, test } from "@playwright/test";

import {
  EMPTY_NOTE,
  noteChanges,
  resolveChanges,
  resolveNote,
  sameNote,
  toggleNoteTag,
} from "./noteConflicts";
import type { ModNote } from "./types";

const mine: ModNote = { tags: ["a", "b"], color: "red", comment: "mine" };
const shared: ModNote = { tags: ["b", "c"], color: "blue", comment: "shared" };
const change = { id: "x", before: mine, after: shared, conflict: true };

test("sameNote ignores tag order", () => {
  expect(sameNote(mine, { ...mine, tags: ["b", "a"] })).toBe(true);
  expect(sameNote(mine, { ...mine, tags: ["a"] })).toBe(false);
  expect(sameNote(mine, { ...mine, color: null })).toBe(false);
});

test("only changed shared notes are listed and conflict when mine has content", () => {
  const changes = noteChanges(
    { same: mine, clash: mine, untouched: mine },
    { same: { ...mine, tags: ["b", "a"] }, clash: shared, fresh: shared },
  );
  expect(changes.map(({ id, conflict }) => [id, conflict])).toEqual([
    ["clash", true],
    ["fresh", false],
  ]);
  expect(changes[1]?.before).toEqual(EMPTY_NOTE);
});

test("shared notes over an empty local note do not conflict", () => {
  const [only] = noteChanges({ x: EMPTY_NOTE }, { x: shared });
  expect(only?.conflict).toBe(false);
});

test("mine and shared resolutions pick a whole side", () => {
  expect(resolveNote(change, "mine")).toEqual(mine);
  expect(resolveNote(change, "shared")).toEqual(shared);
});

test("union deduplicates tags, keeps my color and joins comments", () => {
  expect(resolveNote(change, "union")).toEqual({
    tags: ["a", "b", "c"],
    color: "red",
    comment: "mine\n\nshared",
  });
});

test("union falls back to the shared color and skips empty or repeated comments", () => {
  const sparse = {
    ...change,
    before: { tags: [], color: null, comment: "same" },
    after: { ...shared, comment: "same" },
  };
  expect(resolveNote(sparse, "union")).toEqual({
    tags: ["b", "c"],
    color: "blue",
    comment: "same",
  });
});

test("resolveChanges applies non conflicting notes as shared whatever the choice", () => {
  const fresh = { id: "y", before: EMPTY_NOTE, after: shared, conflict: false };
  expect(resolveChanges([change, fresh], "mine")).toEqual({ x: mine, y: shared });
  expect(resolveChanges([change, fresh], "shared")).toEqual({ x: shared, y: shared });
});

test("toggleNoteTag adds and removes without touching color or comment", () => {
  expect(toggleNoteTag(mine, "c")).toEqual({ ...mine, tags: ["a", "b", "c"] });
  expect(toggleNoteTag(mine, "a")).toEqual({ ...mine, tags: ["b"] });
});
