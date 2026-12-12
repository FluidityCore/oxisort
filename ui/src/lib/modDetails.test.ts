/// <reference types="node" />

import { readFileSync } from "node:fs";

import { expect, test } from "@playwright/test";
import i18n from "i18next";

import { extraFields } from "./modDetails";

function mods(language: string): unknown {
  const url = new URL(`../i18n/locales/${language}/mods.json`, import.meta.url);
  return JSON.parse(readFileSync(url, "utf8"));
}

test.beforeAll(async () => {
  await i18n.init({
    resources: {
      en: { translation: { mods: mods("en") } },
      es: { translation: { mods: mods("es") } },
    },
    lng: "en",
    interpolation: { escapeValue: false },
  });
});

test.afterEach(async () => {
  await i18n.changeLanguage("en");
});

const ZOMBOID_EXTRA = {
  workshop_id: "1000000001",
  version_dir: "42",
  builds: ["41", "42", "42.30"],
  maps: ["TestMap"],
  version_min: "42.0.0",
  version_max: null,
  java_jar: "42/media/java/client/Test.jar",
};

test("a game's own fields get labels in the interface language and lists are joined", async () => {
  expect(extraFields(ZOMBOID_EXTRA)).toEqual([
    { label: "Workshop id", value: "1000000001" },
    { label: "Version folder", value: "42" },
    { label: "Game builds", value: "41, 42, 42.30" },
    { label: "Maps", value: "TestMap" },
    { label: "Minimum game version", value: "42.0.0" },
    { label: "Java code", value: "42/media/java/client/Test.jar" },
  ]);
  await i18n.changeLanguage("es");
  expect(extraFields(ZOMBOID_EXTRA).map((field) => field.label)).toEqual([
    "Id de Workshop",
    "Carpeta de versión",
    "Builds del juego",
    "Mapas",
    "Versión mínima del juego",
    "Código Java",
  ]);
});

test("fields without a label are humanized, and empty values, flags and unlabelled lists are left out", () => {
  const extra = {
    package_id: "test.mod",
    has_code: true,
    count: 0,
    maps: [],
    unordered_requires: ["test-mod-d"],
  };
  expect(extraFields(extra)).toEqual([
    { label: "Package id", value: "test.mod" },
    { label: "Count", value: "0" },
  ]);
});

test("anything but an object has no fields", () => {
  expect(extraFields(null)).toEqual([]);
  expect(extraFields(["a"])).toEqual([]);
  expect(extraFields("text")).toEqual([]);
});
