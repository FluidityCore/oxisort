import { expect, test } from "@playwright/test";

import { compareSnapshots, diffLists } from "./history";
import type { Mod, ModsById } from "./types";

function installed(...ids: string[]): ModsById {
  return Object.fromEntries(ids.map((id) => [id, { name: id } as Mod]));
}

const ALL = installed("a", "b", "c", "d", "e");

test("identical lists have no differences", () => {
  const diff = compareSnapshots(["a", "b", "c"], ["a", "b", "c"], ALL);
  expect(diff).toEqual({ added: [], removed: [], reordered: [], installed: [], uninstalled: [] });
});

test("tells added mods from removed ones", () => {
  const diff = compareSnapshots(["a", "b", "c"], ["b", "c", "d"], ALL);
  expect(diff.added).toEqual(["d"]);
  expect(diff.removed).toEqual(["a"]);
  expect(diff.reordered).toEqual([]);
});

test("a mod that moved is reordered, the ones that stayed are not", () => {
  expect(compareSnapshots(["a", "b", "c"], ["c", "a", "b"], ALL).reordered).toEqual(["c"]);
  expect(compareSnapshots(["a", "b", "c"], ["b", "c", "a"], ALL).reordered).toEqual(["a"]);
});

test("a full reversal moves all but one mod", () => {
  const diff = compareSnapshots(["a", "b", "c", "d"], ["d", "c", "b", "a"], ALL);
  expect(diff.reordered).toHaveLength(3);
  expect(diff.added).toEqual([]);
});

test("adding or removing mods does not count as reordering the rest", () => {
  const diff = compareSnapshots(["a", "b", "c"], ["a", "x", "b", "c"], installed("a", "b", "c"));
  expect(diff.added).toEqual(["x"]);
  expect(diff.reordered).toEqual([]);
});

test("splits the added and removed mods by whether they are installed now", () => {
  const diff = compareSnapshots(["a", "gone"], ["a", "d", "never"], installed("a", "d"));
  expect(diff.added).toEqual(["d", "never"]);
  expect(diff.removed).toEqual(["gone"]);
  expect(diff.installed).toEqual(["d"]);
  expect(diff.uninstalled).toEqual(["never", "gone"]);
});

test("comparing with an empty list", () => {
  expect(compareSnapshots([], ["a", "b"], ALL).added).toEqual(["a", "b"]);
  expect(compareSnapshots(["a", "b"], [], ALL).removed).toEqual(["a", "b"]);
  expect(compareSnapshots([], [], ALL).reordered).toEqual([]);
});

test("diffLists counts what restoring would add and remove", () => {
  expect(diffLists(["a", "b"], ["b", "c", "d"])).toEqual({ added: 1, removed: 2 });
});
