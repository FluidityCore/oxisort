import { expect, test } from "@playwright/test";

import {
  NO_COLOR,
  NO_FILTER,
  filterMods,
  hasCode,
  isFiltering,
  knowsTypes,
  panelFilterCount,
  sourcesOf,
  tagsOf,
  type ModFilter,
} from "./modFilter";
import type { StatsById } from "./modSort";
import { RECENT_DAYS } from "./recentUpdates";
import type { Issue, IssuesById, Mod, ModsById, NotesById } from "./types";

const NOW = 1_800_000_000;
const DAY = 24 * 60 * 60;

function mod(id: string, overrides: Partial<Mod> = {}, extra: Record<string, unknown> = {}): Mod {
  return {
    id: { game: "rimworld", id },
    name: id,
    version: null,
    description: null,
    summary: null,
    url: null,
    preview: null,
    authors: [],
    path: `/mods/${id}`,
    source: "local",
    supported_versions: [],
    requires: [],
    load_after: [],
    load_before: [],
    incompatible_with: [],
    extra,
    ...overrides,
  } as Mod;
}

const MODS: ModsById = {
  alpha: mod(
    "alpha",
    {
      name: "Alpha Tools",
      authors: ["Alice", "Bob"],
      version: "2.1.0",
      supported_versions: ["1.5"],
    },
    { workshop_id: "111222", has_code: true },
  ),
  beta: mod(
    "beta",
    { name: "Beta Pack", source: "workshop", authors: ["Carol"] },
    { has_code: false },
  ),
  gamma: mod("gamma", { name: "Gamma", source: "steamcmd" }),
  delta: mod("delta", { name: "Delta", source: "git" }, { has_code: true }),
};

const NOTES: NotesById = {
  alpha: { color: "red", tags: ["qol", "visual"], comment: "needs a patch for Biotech" },
  beta: { color: "blue", tags: ["qol"], comment: "" },
  gamma: { color: null, tags: ["visual"], comment: "love it" },
};

const IDS = Object.keys(MODS);

function issue(severity: Issue["severity"]): Issue {
  return { kind: "Incompatible", severity, mod_id: { game: "rimworld", id: "x" }, related: [] };
}

function run(
  overrides: Partial<ModFilter>,
  issues: IssuesById = {},
  stats: StatsById | null = null,
): string[] {
  return filterMods(IDS, MODS, issues, stats, { ...NO_FILTER, ...overrides }, NOTES, NOW);
}

function search(field: ModFilter["field"], query: string): string[] {
  return run({ field, query });
}

test.describe("search by field", () => {
  test("name", () => {
    expect(search("name", "alpha")).toEqual(["alpha"]);
    expect(search("name", "ALPHA")).toEqual(["alpha"]);
    expect(search("name", "alice")).toEqual([]);
  });

  test("author", () => {
    expect(search("author", "bob")).toEqual(["alpha"]);
    expect(search("author", "carol")).toEqual(["beta"]);
    expect(search("author", "alpha")).toEqual([]);
  });

  test("package id", () => {
    expect(search("packageId", "bet")).toEqual(["beta"]);
    expect(search("packageId", "Alpha Tools")).toEqual([]);
  });

  test("workshop id", () => {
    expect(search("workshopId", "1112")).toEqual(["alpha"]);
    expect(search("workshopId", "999")).toEqual([]);
  });

  test("version covers the mod's version and the versions it supports", () => {
    expect(search("version", "2.1")).toEqual(["alpha"]);
    expect(search("version", "1.5")).toEqual(["alpha"]);
    expect(search("version", "9")).toEqual([]);
  });

  test("notes", () => {
    expect(search("notes", "biotech")).toEqual(["alpha"]);
    expect(search("notes", "love")).toEqual(["gamma"]);
    expect(search("notes", "qol")).toEqual([]);
  });

  test("tags", () => {
    expect(search("tags", "qol")).toEqual(["alpha", "beta"]);
    expect(search("tags", "vis")).toEqual(["alpha", "gamma"]);
    expect(search("tags", "biotech")).toEqual([]);
  });

  test("all fields looks in every one of them", () => {
    expect(search("all", "alpha")).toEqual(["alpha"]);
    expect(search("all", "carol")).toEqual(["beta"]);
    expect(search("all", "111222")).toEqual(["alpha"]);
    expect(search("all", "love it")).toEqual(["gamma"]);
    expect(search("all", "visual")).toEqual(["alpha", "gamma"]);
    expect(search("all", "nothing like this")).toEqual([]);
  });

  test("a blank query matches everything", () => {
    expect(search("name", "   ")).toEqual(IDS);
  });
});

test.describe("filters", () => {
  test("source, among the sources the scan reports", () => {
    expect(run({ sources: ["workshop"] })).toEqual(["beta"]);
    expect(run({ sources: ["steamcmd", "git"] })).toEqual(["gamma", "delta"]);
    expect(sourcesOf(MODS)).toEqual(["git", "local", "steamcmd", "workshop"]);
  });

  test("issues", () => {
    const issues: IssuesById = {
      alpha: [issue("Error"), issue("Warning")],
      beta: [issue("Warning")],
    };
    expect(run({ issues: "errors" }, issues)).toEqual(["alpha"]);
    expect(run({ issues: "warnings" }, issues)).toEqual(["alpha", "beta"]);
  });

  test("recent", () => {
    const stats: StatsById = {
      alpha: { size: 1, modified: NOW - DAY, remote_updated: null },
      beta: { size: 1, modified: NOW - (RECENT_DAYS + 1) * DAY, remote_updated: null },
    };
    expect(run({ recent: true }, {}, stats)).toEqual(["alpha"]);
  });

  test("recent follows the Workshop time over the folder time, and the chosen number of days", () => {
    const stats: StatsById = {
      // Files touched just now, but the Workshop updated it long ago.
      alpha: { size: 1, modified: NOW, remote_updated: NOW - 30 * DAY },
      // Old files, but the Workshop updated it yesterday.
      beta: { size: 1, modified: NOW - 30 * DAY, remote_updated: NOW - DAY },
      gamma: { size: 1, modified: NOW - 10 * DAY, remote_updated: null },
    };
    expect(run({ recent: true }, {}, stats)).toEqual(["beta"]);
    const ids = filterMods(IDS, MODS, {}, stats, { ...NO_FILTER, recent: true }, {}, NOW, 14);
    expect(ids).toEqual(["beta", "gamma"]);
  });

  test("type: C# mods, XML-only mods, and none of them when the adapter doesn't say", () => {
    expect(run({ type: "code" })).toEqual(["alpha", "delta"]);
    expect(run({ type: "data" })).toEqual(["beta"]);
    expect(run({ type: "all" })).toEqual(IDS);
    expect(hasCode(MODS.gamma)).toBeUndefined();
  });

  test("the type filter exists only when some mod says whether it has code", () => {
    expect(knowsTypes(MODS)).toBe(true);
    expect(knowsTypes({ gamma: MODS.gamma })).toBe(false);
    expect(knowsTypes({})).toBe(false);
  });

  test("tags, any of them", () => {
    expect(run({ tags: ["qol", "visual"], tagMode: "any" })).toEqual(["alpha", "beta", "gamma"]);
    expect(run({ tags: ["qol"], tagMode: "any" })).toEqual(["alpha", "beta"]);
  });

  test("tags, all of them", () => {
    expect(run({ tags: ["qol", "visual"], tagMode: "all" })).toEqual(["alpha"]);
    expect(run({ tags: ["visual"], tagMode: "all" })).toEqual(["alpha", "gamma"]);
    expect(run({ tags: ["qol", "unknown"], tagMode: "all" })).toEqual([]);
  });

  test("tags, mods without any", () => {
    expect(run({ untagged: true })).toEqual(["delta"]);
    expect(run({ untagged: true, tags: ["qol"], tagMode: "any" })).toEqual([
      "alpha",
      "beta",
      "delta",
    ]);
  });

  test("color, with no color as an option of its own", () => {
    expect(run({ colors: ["red"] })).toEqual(["alpha"]);
    expect(run({ colors: ["red", "blue"] })).toEqual(["alpha", "beta"]);
    expect(run({ colors: [NO_COLOR] })).toEqual(["gamma", "delta"]);
  });

  test("filters combine", () => {
    expect(run({ type: "code", colors: ["red"], query: "alpha", field: "name" })).toEqual([
      "alpha",
    ]);
    expect(run({ type: "code", colors: ["blue"] })).toEqual([]);
  });
});

test.describe("what counts as filtering", () => {
  test("nothing on means not filtering", () => {
    expect(isFiltering(NO_FILTER)).toBe(false);
    expect(panelFilterCount(NO_FILTER)).toBe(0);
  });

  test("the search field and hide/dim alone don't filter", () => {
    expect(isFiltering({ ...NO_FILTER, field: "author", hide: false })).toBe(false);
  });

  test("each filter does", () => {
    const on: Partial<ModFilter>[] = [
      { query: "x" },
      { sources: ["local"] },
      { issues: "errors" },
      { recent: true },
      { type: "code" },
      { tags: ["qol"] },
      { untagged: true },
      { colors: ["red"] },
    ];
    for (const change of on) expect(isFiltering({ ...NO_FILTER, ...change })).toBe(true);
  });

  test("the panel counts type, tags and color", () => {
    const all: ModFilter = { ...NO_FILTER, type: "data", tags: ["a"], colors: ["red"] };
    expect(panelFilterCount(all)).toBe(3);
  });
});

test("tagsOf lists each tag once, sorted", () => {
  expect(tagsOf(NOTES)).toEqual(["qol", "visual"]);
});

test("version filter only shows mods with an unsupported-version warning", () => {
  const versionIssue: Issue = { ...issue("Warning"), kind: "UnsupportedVersion", related: ["1.6"] };
  expect(
    run(
      { issues: "versions" },
      { alpha: [versionIssue], beta: [issue("Warning")], gamma: [issue("Error")] },
    ),
  ).toEqual(["alpha"]);
  expect(run({ issues: "versions" })).toEqual([]);
  expect(isFiltering({ ...NO_FILTER, issues: "versions" })).toBe(true);
});
