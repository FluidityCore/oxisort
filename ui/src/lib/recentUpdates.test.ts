import { expect, test } from "@playwright/test";

import type { StatsById } from "./modSort";
import {
  RECENT_DAYS,
  isRecentlyUpdated,
  recentIds,
  recentMark,
  updatedAt,
  withWorkshopTimes,
} from "./recentUpdates";
import type { FolderStats, ModUpdate } from "./types";

const NOW = 1_800_000_000;
const DAY = 24 * 60 * 60;

function stats(modified: number | null, remote_updated: number | null): FolderStats {
  return { size: 1, modified, remote_updated };
}

test.describe("recent updates", () => {
  test("the Workshop time wins over the folder time, which is the fallback", () => {
    expect(updatedAt(stats(100, 200))).toBe(200);
    expect(updatedAt(stats(100, null))).toBe(100);
    expect(updatedAt(stats(null, null))).toBeNull();
    expect(updatedAt(undefined)).toBeNull();
  });

  test("a mod is recent up to the chosen number of days, never without a time", () => {
    const fresh = stats(NOW - 3 * DAY, null);
    expect(isRecentlyUpdated(fresh, RECENT_DAYS, NOW)).toBe(true);
    expect(isRecentlyUpdated(fresh, 2, NOW)).toBe(false);
    expect(isRecentlyUpdated(stats(NOW - RECENT_DAYS * DAY, null), RECENT_DAYS, NOW)).toBe(true);
    expect(isRecentlyUpdated(stats(null, null), RECENT_DAYS, NOW)).toBe(false);
    expect(isRecentlyUpdated(undefined, RECENT_DAYS, NOW)).toBe(false);
  });

  test("recentIds keeps the mods updated in the window", () => {
    const all: StatsById = {
      a: stats(NOW, NOW - 30 * DAY),
      b: stats(NOW - 30 * DAY, NOW - DAY),
      c: stats(NOW - DAY, null),
    };
    expect([...recentIds(["a", "b", "c", "d"], all, 7, NOW)]).toEqual(["b", "c"]);
    expect(recentIds(["a"], null, 7, NOW).size).toBe(0);
  });

  test("only a mod with a Workshop time can open its changelog", () => {
    let opened = 0;
    const open = () => (opened += 1);
    const workshop = recentMark(stats(0, Date.now() / 1000), 7, open);
    workshop?.onOpen?.();
    expect(opened).toBe(1);
    expect(workshop?.days).toBe(7);

    const local = recentMark(stats(Date.now() / 1000, null), 7, open);
    expect(local).toEqual({ days: 7, onOpen: undefined });
    expect(recentMark(stats(0, 0), 7, open)).toBeUndefined();
  });

  test("the times of a mod update check replace the installed copy's", () => {
    const base: StatsById = { a: stats(5, 10), b: stats(6, null) };
    const updates: ModUpdate[] = [
      { mod_id: "a", title: "A", local_updated: 10, remote_updated: 20, remote_id: "1", url: "" },
      { mod_id: "gone", title: "G", local_updated: 1, remote_updated: 2, remote_id: "2", url: "" },
    ];
    const merged = withWorkshopTimes(base, updates);
    expect(merged?.a.remote_updated).toBe(20);
    expect(merged?.b).toEqual(base.b);
    expect(merged).not.toBe(base);
    expect(base.a.remote_updated).toBe(10);
    expect(withWorkshopTimes(base, [])).toBe(base);
    expect(withWorkshopTimes(null, updates)).toBeNull();
  });
});
