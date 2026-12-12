import { expect, test } from "@playwright/test";

import { saveMark, savedDifferences } from "./lastSave";

const SAVE = {
  ids: new Set(["core", "kept", "dropped", "updated"]),
  changed: new Set(["updated"]),
};

test("an active mod missing from the save is new; one in the save is unmarked", () => {
  expect(saveMark("active", "fresh", SAVE)).toBe("new");
  expect(saveMark("active", "kept", SAVE)).toBeUndefined();
});

test("an active mod the save has with another version is marked", () => {
  expect(saveMark("active", "updated", SAVE)).toBe("changed");
  expect(saveMark("inactive", "updated", SAVE)).toBe("inSave");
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
  const differing = savedDifferences(["core", "fresh", "updated"], ["dropped", "other"], SAVE);
  expect([...differing].sort()).toEqual(["dropped", "fresh", "updated"]);
});
