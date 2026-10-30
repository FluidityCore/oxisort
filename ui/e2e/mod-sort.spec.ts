import { expect, test } from "@playwright/test";

import { sortMods, type InactiveSort, type SortField, type StatsById } from "../src/lib/modSort";
import { loadSort, saveSort } from "../src/lib/sortPreference";
import type { ModNote, ModsById, NotesById } from "../src/lib/types";

// Pure ordering rules: these don't launch the app.

function mod(id: string, name: string, version: string | null, authors: string[] = []) {
  return {
    id: { game: "test", id },
    name,
    version,
    description: null,
    summary: null,
    url: null,
    preview: null,
    authors,
    path: `/mods/${id}`,
    source: "local",
    supported_versions: [],
    requires: [],
    alternatives: {},
    load_after: [],
    load_before: [],
    incompatible_with: [],
    extra: {},
  };
}

const MODS: ModsById = Object.fromEntries(
  [
    mod("b.mod", "Bravo", "1.10"),
    mod("a.mod", "Alpha", "1.9"),
    mod("c.mod", "Charlie", null),
    mod("d.mod", "Delta", "2.0"),
  ].map((found) => [found.id.id, found]),
);

const IDS = ["b.mod", "a.mod", "c.mod", "d.mod"];

function note(color: string | null, tags: string[]): ModNote {
  return { color, tags, comment: "" };
}

const NOTES: NotesById = {
  "a.mod": note("blue", ["qol", "art"]),
  "b.mod": note("red", ["zoo"]),
  "c.mod": note(null, []),
  "d.mod": note("green", ["art", "qol"]),
};

const STATS: StatsById = {
  "a.mod": { size: 1, modified: 1, remote_updated: 300 },
  "b.mod": { size: 1, modified: 1, remote_updated: 100 },
  "c.mod": { size: 1, modified: 1, remote_updated: null },
  // d.mod has no stats at all.
};

function order(field: SortField, direction: "asc" | "desc" = "asc"): string[] {
  const sort: InactiveSort = { field, direction };
  return sortMods(IDS, MODS, { stats: STATS, notes: NOTES }, sort);
}

test("version sorts number by number and puts mods without one last", () => {
  expect(order("version")).toEqual(["a.mod", "b.mod", "d.mod", "c.mod"]);
  expect(order("version", "desc")).toEqual(["d.mod", "b.mod", "a.mod", "c.mod"]);
});

test("package id sorts alphabetically", () => {
  expect(order("packageId")).toEqual(["a.mod", "b.mod", "c.mod", "d.mod"]);
  expect(order("packageId", "desc")).toEqual(["d.mod", "c.mod", "b.mod", "a.mod"]);
});

test("color follows the palette order and puts uncolored mods last", () => {
  expect(order("color")).toEqual(["b.mod", "d.mod", "a.mod", "c.mod"]);
  expect(order("color", "desc")).toEqual(["a.mod", "d.mod", "b.mod", "c.mod"]);
});

test("tags sort by the mod's tags in alphabetical order and put untagged mods last", () => {
  // a and d share the tags "art, qol", so they fall back to name.
  expect(order("tags")).toEqual(["a.mod", "d.mod", "b.mod", "c.mod"]);
  expect(order("tags", "desc")).toEqual(["b.mod", "a.mod", "d.mod", "c.mod"]);
});

test("the Workshop update time sorts oldest first and puts mods without one last", () => {
  expect(order("remoteUpdated")).toEqual(["b.mod", "a.mod", "c.mod", "d.mod"]);
  expect(order("remoteUpdated", "desc")).toEqual(["a.mod", "b.mod", "c.mod", "d.mod"]);
});

test("the chosen sort is remembered, including the new fields", () => {
  const store = new Map<string, string>();
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: {
      getItem: (key: string) => store.get(key) ?? null,
      setItem: (key: string, value: string) => store.set(key, value),
    },
  });
  for (const field of ["version", "packageId", "color", "tags", "remoteUpdated"] as const) {
    saveSort({ field, direction: "desc" });
    expect(loadSort()).toEqual({ field, direction: "desc" });
  }
});
