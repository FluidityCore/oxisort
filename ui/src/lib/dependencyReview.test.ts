/// <reference types="node" />

import { readFileSync } from "node:fs";

import { expect, test } from "@playwright/test";
import i18n from "i18next";

import { needsReview, reviewDependencies } from "./dependencyReview";
import { describeIssue } from "./messages";
import type { Issue, Mod } from "./types";

function mod(id: string, requires: Mod["requires"] = []): Mod {
  return {
    id: { game: "testgame", id },
    name: `Test ${id}`,
    version: null,
    description: null,
    summary: null,
    url: null,
    preview: null,
    authors: [],
    path: `/test/${id}`,
    source: "test",
    supported_versions: [],
    requires,
    alternatives: {},
    load_after: [],
    load_before: [],
    incompatible_with: [],
    extra: null,
  };
}

test("required dependencies retain their names and review status", () => {
  const mods = { a: mod("a", [{ id: "b", optional: false, required_version: null }]), b: mod("b") };
  const rows = reviewDependencies(["a"], ["b"], [], mods);
  expect(rows).toEqual([{ id: "b", status: "inactive", requiredBy: ["Test a"] }]);
  expect(needsReview(rows)).toBe(true);
  const satisfied = reviewDependencies(["b", "a"], [], [], mods);
  expect(satisfied).toEqual([{ id: "b", status: "satisfied", requiredBy: ["Test a"] }]);
  expect(needsReview(satisfied)).toBe(false);
});

test("optional dependencies do not request activation or appear as required", () => {
  const mods = { a: mod("a", [{ id: "b", optional: true, required_version: "v10" }]), b: mod("b") };
  expect(reviewDependencies(["a"], [], [], mods)).toEqual([]);
  expect(reviewDependencies(["b", "a"], [], [], mods)).toEqual([]);
});

test("version warnings name the dependency and keep version values literal", async () => {
  const errors = JSON.parse(
    readFileSync(new URL("../i18n/locales/en/errors.json", import.meta.url), "utf8"),
  ) as { issue: { dependencyVersion: string } };
  await i18n.init({ resources: { en: { translation: { errors } } }, lng: "en" });
  const issue: Issue = {
    kind: "DependencyVersion",
    severity: "Warning",
    mod_id: { game: "testgame", id: "a" },
    related: ["b", "v10", "v2"],
  };
  const mods = { b: mod("b"), v10: mod("v10") };
  expect(describeIssue(issue, mods)).toBe("Requires Test b version v10 or newer (active: v2)");
});
