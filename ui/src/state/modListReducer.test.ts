import { expect, test } from "@playwright/test";

import type { Mod, ScanResult } from "../lib/types";
import { DEFAULT_SORT } from "../lib/modSort";
import { modListReducer } from "./modListReducer";

function installed(id: string): Mod {
  return {
    id: { game: "test", id },
    name: id,
    path: id,
    source: "workshop",
    version: null,
    description: null,
    summary: null,
    url: null,
    preview: null,
    authors: [],
    supported_versions: [],
    requires: [],
    alternatives: {},
    load_after: [],
    load_before: [],
    incompatible_with: [],
    extra: null,
  };
}

function ready(active: string[], mods: string[]) {
  const scan: ScanResult = {
    paths: { game_dir: "game", config_dir: null, mod_roots: [] },
    game_version: null,
    report: { mods: mods.map(installed), issues: [], official: [] },
    active,
    community_rules: null,
    renamed: [],
  };
  const notes = { mods: {}, dividers: [] };
  return modListReducer({ status: "loading" }, { type: "loaded", scan, sort: DEFAULT_SORT, notes });
}

test("a renamed mod takes the place of the missing one in the list", () => {
  const state = ready(["test.a", "test.old", "test.b"], ["test.a", "test.b", "test.new"]);
  const replaced = modListReducer(state, {
    type: "replaceMissing",
    from: "test.old",
    to: "test.new",
  });
  if (replaced.status !== "ready") throw new Error("Expected a ready list");
  expect(replaced.active).toEqual(["test.a", "test.new", "test.b"]);
  expect(replaced.missing).toEqual([]);
  expect(replaced.inactive).toEqual([]);
});

test("a missing mod first in the list is replaced at the start", () => {
  const state = ready(["test.old", "test.a"], ["test.a", "test.new"]);
  const replaced = modListReducer(state, {
    type: "replaceMissing",
    from: "test.old",
    to: "test.new",
  });
  if (replaced.status !== "ready") throw new Error("Expected a ready list");
  expect(replaced.active).toEqual(["test.new", "test.a"]);
});
