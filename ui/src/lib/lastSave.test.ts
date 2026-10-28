import { expect, test } from "@playwright/test";

import { saveMark, savedDifferences } from "./lastSave";

const SAVE = new Set(["core", "kept", "dropped"]);

test("an active mod missing from the save is new; one in the save is unmarked", () => {
  expect(saveMark("active", "fresh", SAVE)).toBe("new");
  expect(saveMark("active", "kept", SAVE)).toBeUndefined();
});

test("an inactive mod that the save has is marked; one it doesn't have is not", () => {
  expect(saveMark("inactive", "dropped", SAVE)).toBe("inSave");
  expect(saveMark("inactive", "other", SAVE)).toBeUndefined();
});

test("nothing is marked without a save to compare with", () => {
  expect(saveMark("active", "fresh", undefined)).toBeUndefined();
  expect(savedDifferences(["fresh"], ["dropped"], undefined).size).toBe(0);
});

test("the differences gather both lists", () => {
  const differing = savedDifferences(["core", "fresh"], ["dropped", "other"], SAVE);
  expect([...differing].sort()).toEqual(["dropped", "fresh"]);
});
