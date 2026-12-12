/// <reference types="node" />

import { readFileSync } from "node:fs";

import { expect, test } from "@playwright/test";
import i18n from "i18next";

import type { GameTerms } from "@/bindings";

import { manifestName, modIdLabel } from "./gameTerms";
import { scanIssueText } from "./integrity";
import type { ScanIssue } from "./types";

function locale(file: string): unknown {
  return JSON.parse(readFileSync(new URL(`../i18n/locales/en/${file}`, import.meta.url), "utf8"));
}

const RIMWORLD: GameTerms = {
  manifest: "About/About.xml",
  id_field: "packageId",
  launch_example: "-popupwindow",
};
const ZOMBOID: GameTerms = { manifest: "mod.info", id_field: "id", launch_example: "-debug" };
const FACTORIO: GameTerms = { manifest: "info.json", id_field: "name", launch_example: null };

test.beforeAll(async () => {
  const translation = { integrity: locale("integrity.json"), mods: locale("mods.json") };
  await i18n.init({
    resources: { en: { translation } },
    lng: "en",
    interpolation: { escapeValue: false },
  });
});

test("the manifest's name leaves out the folders it sits in", () => {
  expect(manifestName(RIMWORLD)).toBe("About.xml");
  expect(manifestName(ZOMBOID)).toBe("mod.info");
});

test("the mod id keeps the name the dictionary has for the game's id field", () => {
  expect(modIdLabel(RIMWORLD, "sort")).toBe("Package ID");
  expect(modIdLabel(RIMWORLD, "search")).toBe("Package id");
});

test("a game whose id field the dictionary doesn't name gets a plain mod id", () => {
  expect(modIdLabel(ZOMBOID, "sort")).toBe("Mod ID");
  expect(modIdLabel(ZOMBOID, "search")).toBe("Mod id");
  // `name` is also a sort field of its own; the id isn't mistaken for it.
  expect(modIdLabel(FACTORIO, "sort")).toBe("Mod ID");
});

test("a folder without a manifest names the game's own manifest", () => {
  const issue = (path: string): ScanIssue => ({ path, kind: "MissingManifest", message: "" });
  expect(scanIssueText(issue("Mods/Broken"), RIMWORLD)).toBe("missing About/About.xml");
  expect(scanIssueText(issue("mods/Broken"), ZOMBOID)).toBe("missing mod.info");
});
