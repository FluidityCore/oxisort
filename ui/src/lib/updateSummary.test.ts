import { expect, test } from "@playwright/test";

import type { AvailableUpdates, DownloadStatus, UpdateAllReport } from "@/bindings";

import { followsSteamCmd, summaryOf, updateCount, withSteamCmdResult } from "./updateSummary";

const TITLES = { "11": "Workshop A", "22": "Workshop B" };

function report(workshop: Partial<UpdateAllReport["workshop"]>): UpdateAllReport {
  return {
    github: { updated: ["GH Mod"], failed: [{ name: "GH Broken", reason: "bad zip" }] },
    workshop: { route: null, started: [], failed: [], ...workshop },
  };
}

test("counts the mods of both sources", () => {
  const available: AvailableUpdates = {
    workshop: [{ remote_id: "11" }, { remote_id: "22" }] as AvailableUpdates["workshop"],
    github: [{ mod_id: "gh" }] as AvailableUpdates["github"],
    github_error: null,
  };
  expect(updateCount(available)).toBe(3);
});

test("a SteamCMD download is followed only when it started something", () => {
  expect(followsSteamCmd(report({ route: "SteamCmd", started: ["11"] }))).toBe(true);
  expect(followsSteamCmd(report({ route: "SteamCmd", failed: [] }))).toBe(false);
  expect(followsSteamCmd(report({ route: "Steam", started: ["11"] }))).toBe(false);
});

test("through Steam the started items are only requested, and failures name the mod", () => {
  const summary = summaryOf(
    report({
      route: "Steam",
      started: ["11"],
      failed: [{ workshop_id: "22", reason: "Access denied" }],
    }),
    TITLES,
  );
  expect(summary).toEqual({
    updated: ["GH Mod"],
    requested: ["Workshop A"],
    failed: [
      { name: "GH Broken", reason: "bad zip" },
      { name: "Workshop B", reason: "Access denied" },
    ],
  });
});

test("a finished SteamCMD download adds what it got and why the rest failed", () => {
  const status: DownloadStatus = {
    phase: "Finished",
    items: [
      { id: "11", state: "Downloaded", detail: null },
      { id: "22", state: "Failed", detail: "No subscription" },
      { id: "33", state: "Skipped", detail: null },
    ],
    log: [],
    error: null,
  };
  const summary = withSteamCmdResult(
    summaryOf(report({ route: "SteamCmd", started: ["11", "22", "33"] }), TITLES),
    status,
    TITLES,
    "Cancelled",
  );
  expect(summary.updated).toEqual(["GH Mod", "Workshop A"]);
  expect(summary.requested).toEqual([]);
  expect(summary.failed).toEqual([
    { name: "GH Broken", reason: "bad zip" },
    { name: "Workshop B", reason: "No subscription" },
    { name: "33", reason: "Cancelled" },
  ]);
});
