import { expect, test } from "@playwright/test";
import type { InstanceSummary_Serialize } from "../bindings";
import { instanceOrder, instanceView } from "./instanceView";

function instance(
  name: string,
  fields: Partial<InstanceSummary_Serialize> = {},
): InstanceSummary_Serialize {
  return {
    key: `example@${name.toLowerCase()}`,
    name,
    is_default: false,
    game_version: null,
    active_mod_count: null,
    last_used: null,
    last_played: null,
    played_seconds: 0,
    has_cover: false,
    ...fields,
  };
}

const fixtures = [
  instance("Zebra", {
    game_version: "1.9",
    active_mod_count: 5,
    last_played: "2026-10-01T00:00:00Z",
  }),
  instance("alpha", {
    game_version: "1.10",
    active_mod_count: 20,
    last_played: "2026-10-03T00:00:00Z",
  }),
  instance("Beta"),
];

test("manual is the default, preserves source order and never mutates its input", () => {
  expect(instanceOrder(null)).toBe("manual");
  expect(instanceOrder("invalid")).toBe("manual");
  expect(instanceOrder("lastPlayed")).toBe("lastPlayed");
  expect(instanceView(fixtures, "", "manual")).toEqual(fixtures);
  instanceView(fixtures, "", "name");
  expect(fixtures.map((item) => item.name)).toEqual(["Zebra", "alpha", "Beta"]);
});

test("search trims whitespace, ignores case and can return no matches", () => {
  expect(instanceView(fixtures, " ALP ", "manual").map((item) => item.name)).toEqual(["alpha"]);
  expect(instanceView(fixtures, "other", "manual")).toEqual([]);
  expect(instanceView([], "", "manual")).toEqual([]);
});

test("name order is ascending and natural", () => {
  expect(instanceView(fixtures, "", "name").map((item) => item.name)).toEqual([
    "alpha",
    "Beta",
    "Zebra",
  ]);
  const numbered = [instance("Pack 10"), instance("Pack 2")];
  expect(instanceView(numbered, "", "name").map((item) => item.name)).toEqual([
    "Pack 2",
    "Pack 10",
  ]);
});

for (const order of ["lastPlayed", "mods", "version"] as const) {
  test(`${order} is descending with unknown values last`, () => {
    expect(instanceView(fixtures, "", order).map((item) => item.name)).toEqual([
      "alpha",
      "Zebra",
      "Beta",
    ]);
    expect(instanceView(fixtures, "a", order).map((item) => item.name)).toEqual([
      "alpha",
      "Zebra",
      "Beta",
    ]);
  });
}

test("last played order ignores selection dates and ties are resolved by name", () => {
  const instances = [instance("Z", { last_used: "2026-11-01T00:00:00Z" }), instance("A")];
  expect(instanceView(instances, "", "lastPlayed").map((item) => item.name)).toEqual(["A", "Z"]);
  expect(
    instanceView([instance("Unknown"), instance("Zero", { active_mod_count: 0 })], "", "mods").map(
      (item) => item.name,
    ),
  ).toEqual(["Zero", "Unknown"]);
});
