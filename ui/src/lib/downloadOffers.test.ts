import { expect, test } from "@playwright/test";

import type { DownloadedMod } from "@/bindings";

import { DOWNLOADS_GRACE_SECS, freshOffers, watchSince } from "./downloadOffers";

function zip(path: string): DownloadedMod {
  return { path, name: "a", version: "1.0.0", file_name: "a_1.0.0.zip" };
}

test("offers each new zip once and skips what was offered or ignored", () => {
  const found = [
    zip("C:\\Downloads\\a.zip"),
    zip("C:\\Downloads\\b.zip"),
    zip("C:\\Downloads\\a.zip"),
  ];
  const seen = new Set(["C:\\Downloads\\b.zip"]);
  expect(freshOffers(found, seen).map((mod) => mod.path)).toEqual(["C:\\Downloads\\a.zip"]);
  expect(freshOffers([], seen)).toEqual([]);
});

test("watching starts a little before now and never before the epoch", () => {
  expect(watchSince(1_000_000_000_000)).toBe(1_000_000_000 - DOWNLOADS_GRACE_SECS);
  expect(watchSince(5_000)).toBe(0);
});
