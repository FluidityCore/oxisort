import { expect, test } from "@playwright/test";

import type { DuplicateRule, RuleComments } from "./types";
import { commentOf, duplicateOf, ruleKey, setComment } from "./userRules";

const KEY = ruleKey("load_after", "b");

test("a rule's key names its kind and value", () => {
  expect(KEY).toBe("load_after:b");
  expect(ruleKey("tier", "load last")).toBe("tier:load last");
});

test("a comment is stored trimmed under its mod and rule", () => {
  const comments = setComment({}, "a", KEY, "  needs b's patch ");
  expect(comments).toEqual({ a: { [KEY]: "needs b's patch" } });
  expect(commentOf(comments, "a", KEY)).toBe("needs b's patch");
  expect(commentOf(comments, "a", "load_before:b")).toBe("");
});

test("a blank comment removes the note and leaves the others", () => {
  const start: RuleComments = {
    a: { [KEY]: "one", "load_before:c": "two" },
    z: { [KEY]: "three" },
  };
  const cleared = setComment(start, "a", KEY, "   ");
  expect(cleared).toEqual({ a: { "load_before:c": "two" }, z: { [KEY]: "three" } });
  expect(setComment(cleared, "a", "load_before:c", "")).toEqual({ z: { [KEY]: "three" } });
});

test("setting a comment doesn't change the original", () => {
  const start: RuleComments = { a: { [KEY]: "one" } };
  setComment(start, "a", KEY, "changed");
  expect(start).toEqual({ a: { [KEY]: "one" } });
});

test("a duplicate is found by mod and rule", () => {
  const duplicates: DuplicateRule[] = [{ mod_id: "a", key: KEY, source: "Community" }];
  expect(duplicateOf(duplicates, "a", KEY)?.source).toBe("Community");
  expect(duplicateOf(duplicates, "b", KEY)).toBeUndefined();
});
