import { expect, test } from "@playwright/test";

import type { Mod, ScanResult } from "../lib/types";
import { DEFAULT_SORT } from "../lib/modSort";
import { hasUnsavedChanges, modListReducer } from "./modListReducer";

function copy(path: string, source: string): Mod {
  return {
    id: { game: "test", id: "test.a" },
    name: path,
    path,
    source,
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

test("changing a copy updates details and keeps order, selection and notes", () => {
  const local = copy("local", "local");
  const workshop = copy("workshop", "workshop");
  const scan: ScanResult = {
    paths: { game_dir: "game", config_dir: null, mod_roots: [] },
    game_version: null,
    report: { mods: [local, workshop], issues: [], official: [] },
    active: ["test.a"],
    community_rules: null,
    renamed: [],
  };
  const notes = {
    mods: { "test.a": { tags: ["keep"], color: null, comment: "Note" } },
    dividers: [],
  };
  const loaded = modListReducer(
    { status: "loading" },
    { type: "loaded", scan, sort: DEFAULT_SORT, notes },
  );
  const changed = modListReducer(loaded, { type: "copies", mods: [workshop, local] });
  if (loaded.status !== "ready" || changed.status !== "ready")
    throw new Error("Expected a ready list");
  expect(changed.mods["test.a"].path).toBe("workshop");
  expect(changed.copies["test.a"][0].path).toBe("workshop");
  expect(changed.active).toEqual(loaded.active);
  expect(changed.active).not.toBe(loaded.active);
  expect(changed.selection).toEqual(loaded.selection);
  expect(changed.notes).toEqual(notes.mods);
  expect(hasUnsavedChanges(changed)).toBe(true);
  const saved = modListReducer(changed, { type: "saved", ids: changed.active, dividers: [] });
  expect(hasUnsavedChanges(saved)).toBe(false);
});
