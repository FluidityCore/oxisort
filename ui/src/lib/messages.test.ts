/// <reference types="node" />

import { readFileSync } from "node:fs";

import { expect, test } from "@playwright/test";
import i18n from "i18next";

import { describeIssue } from "./messages";
import type { Issue } from "./types";
import { describeIgnoredKind, issueKindTag } from "./userRules";

function locale(file: string): unknown {
  return JSON.parse(readFileSync(new URL(`../i18n/locales/en/${file}`, import.meta.url), "utf8"));
}

function gameIssue(code: string, related: string[]): Issue {
  return {
    kind: { GameSpecific: { code } },
    severity: "Warning",
    mod_id: { game: "testgame", id: "a" },
    related,
  };
}

test.beforeAll(async () => {
  const translation = { errors: locale("errors.json"), rules: locale("rules.json") };
  await i18n.init({
    resources: { en: { translation } },
    lng: "en",
    interpolation: { escapeValue: false },
  });
});

test("a game-specific issue is worded by its code, with its details", () => {
  const issue = gameIssue("java_mod_not_approved", ["42/media/java/client/Test.jar"]);
  expect(describeIssue(issue, {})).toBe(
    "ZombieBuddy hasn't approved this mod's Java code (42/media/java/client/Test.jar): the game will stop at its approval dialog.",
  );
});

test("a game-specific message can name each detail by its position", () => {
  const issue = gameIssue("bannerlord_older_game_version", ["v1.4.8", "v1.5.7"]);
  expect(describeIssue(issue, {})).toBe(
    "Made for game version v1.4.8, older than the installed v1.5.7: it may not work.",
  );
  expect(describeIgnoredKind(issueKindTag(issue))).toBe("Made for an older game version");
});

test("an unknown game-specific code shows the code and its details", () => {
  expect(describeIssue(gameIssue("test_unknown", ["detail"]), {})).toBe("test_unknown: detail");
  expect(describeIssue(gameIssue("test_unknown", []), {})).toBe("test_unknown");
});

test("a game-specific issue is ignored by its code, named in the rules", () => {
  const tag = issueKindTag(gameIssue("zombiebuddy_outdated", []));
  expect(tag).toBe("zombiebuddy_outdated");
  expect(describeIgnoredKind(tag)).toBe("ZombieBuddy outdated");
  expect(describeIgnoredKind("test_unknown")).toBe("test_unknown");
});
