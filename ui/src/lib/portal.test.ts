import { expect, test } from "@playwright/test";

import type { DropReport, PlannedMod, PortalInstall } from "@/bindings";

import {
  clampPage,
  fileLabel,
  formatDownloads,
  hitBadge,
  installOutcome,
  installedNames,
  neededZips,
  pageCount,
  summarizeDrop,
  zipPaths,
} from "./portal";

test("a newer release wins over the installed badge", () => {
  expect(hitBadge({ installed_version: "1.0.0", update_available: true })).toBe("update");
  expect(hitBadge({ installed_version: "1.0.0", update_available: false })).toBe("installed");
  expect(hitBadge({ installed_version: null, update_available: false })).toBeNull();
});

test("pages count from one and never run out", () => {
  expect(pageCount(0)).toBe(1);
  expect(pageCount(50)).toBe(1);
  expect(pageCount(51)).toBe(2);
  expect(clampPage(0, 120)).toBe(1);
  expect(clampPage(9, 120)).toBe(3);
});

test("keeps only zip files, once each", () => {
  const paths = ["C:\\mods\\a_1.0.0.ZIP", "notes.txt", "/tmp/b.zip", "/tmp/b.zip"];
  expect(zipPaths(paths)).toEqual(["C:\\mods\\a_1.0.0.ZIP", "/tmp/b.zip"]);
});

test("labels a file by its last segment on either kind of path", () => {
  expect(fileLabel("C:\\Users\\me\\a_1.0.0.zip")).toBe("a_1.0.0.zip");
  expect(fileLabel("/home/me/a_1.0.0.zip")).toBe("a_1.0.0.zip");
});

test("formats download counts compactly", () => {
  expect(formatDownloads(950, "en")).toBe("950");
  expect(formatDownloads(1_200_000, "en")).toBe("1.2M");
});

test("names the installed mods with their versions", () => {
  const mods = [
    { name: "a", version: "1.0.0", file_name: "a_1.0.0.zip" },
    { name: "b", version: "2.1.0", file_name: "b_2.1.0.zip" },
  ];
  expect(installedNames(mods)).toBe("a 1.0.0, b 2.1.0");
});

test("splits a drop report into installed, failed and still missing", () => {
  const report: DropReport = {
    files: [
      {
        path: "a.zip",
        installed: { name: "a", version: "1.0.0", file_name: "a_1.0.0.zip" },
        error: null,
      },
      { path: "b.zip", installed: null, error: { kind: "NotAMod", detail: "no info.json" } },
      { path: "c.zip", installed: null, error: { kind: "NotAZip" } },
    ],
    still_missing: ["d_1.0.0.zip"],
  };
  const summary = summarizeDrop(report);
  expect(summary.installed.map((mod) => mod.name)).toEqual(["a"]);
  expect(summary.failed).toEqual([
    { path: "b.zip", kind: "NotAMod", detail: "no info.json" },
    { path: "c.zip", kind: "NotAZip", detail: "" },
  ]);
  expect(summary.missing).toEqual(["d_1.0.0.zip"]);
});

test("lists the zips of a plan with the page of each", () => {
  const mods = [
    { file_name: "a_1.0.0.zip", page_url: "https://mods.example/a" },
    { file_name: "b_2.0.0.zip", page_url: "https://mods.example/b" },
  ] as PlannedMod[];
  expect(neededZips(mods)).toEqual([
    { fileName: "a_1.0.0.zip", pageUrl: "https://mods.example/a" },
    { fileName: "b_2.0.0.zip", pageUrl: "https://mods.example/b" },
  ]);
});

test("an install without a session still reports what it placed", () => {
  const installed = [{ name: "a", version: "1.0.0", file_name: "a_1.0.0.zip" }];
  const done: PortalInstall = { kind: "Installed", mods: installed, missing: [], conflicts: [] };
  expect(installOutcome(done)).toEqual({ kind: "done", installed });
  expect(installOutcome({ kind: "NeedsSession", installed })).toEqual({
    kind: "needsSession",
    installed,
  });
});
