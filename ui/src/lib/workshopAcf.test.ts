import { expect, test } from "@playwright/test";

import { type AcfEntry, filterEntries, removable, rowKey } from "./workshopAcf";

const FORMAT = { locale: "en-US", yes: "Yes", no: "No" };

function entry(overrides: Partial<AcfEntry>): AcfEntry {
  return {
    workshop_id: "1",
    mod_id: null,
    mod_name: null,
    source: "Steam",
    time_updated: null,
    time_touched: null,
    size: null,
    active: false,
    ...overrides,
  };
}

const ENTRIES = [
  entry({ workshop_id: "111", mod_id: "a.mod", mod_name: "Alpha Mod", active: true, size: 2048 }),
  entry({ workshop_id: "222", mod_id: "b.mod", mod_name: "Beta Mod", source: "SteamCmd" }),
  entry({ workshop_id: "311" }),
];

test("without search text every entry stays", () => {
  expect(filterEntries(ENTRIES, { id: "  ", mod: "" }, FORMAT)).toEqual(ENTRIES);
});

test("each column filters on what its cells show, ignoring case", () => {
  const ids = (filters: Parameters<typeof filterEntries>[1]) =>
    filterEntries(ENTRIES, filters, FORMAT).map((found) => found.workshop_id);
  expect(ids({ id: "11" })).toEqual(["111", "311"]);
  expect(ids({ mod: "BETA" })).toEqual(["222"]);
  expect(ids({ source: "steamcmd" })).toEqual(["222"]);
  expect(ids({ active: "yes" })).toEqual(["111"]);
  expect(ids({ size: "2.0 KB" })).toEqual(["111"]);
});

test("columns filter together", () => {
  const found = filterEntries(ENTRIES, { id: "11", mod: "alpha" }, FORMAT);
  expect(found.map(rowKey)).toEqual(["Steam:111"]);
});

test("removal splits installed mods by source and skips items without a mod", () => {
  const picked = [...ENTRIES, entry({ workshop_id: "111", mod_id: "a.mod" })];
  expect(removable(picked)).toEqual({ unsubscribe: ["a.mod"], remove: ["b.mod"] });
});
