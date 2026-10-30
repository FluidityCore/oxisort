/// <reference types="node" />

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "@playwright/test";

type Tree = { [key: string]: string | Tree };

const LOCALES = join(fileURLToPath(new URL(".", import.meta.url)), "locales");
const SOURCE = "en";
const PLURAL = /^(.+)_(zero|one|two|few|many|other)$/;

function read(language: string, file: string): Tree {
  return JSON.parse(readFileSync(join(LOCALES, language, file), "utf8")) as Tree;
}

function namespaces(language: string): string[] {
  return readdirSync(join(LOCALES, language)).filter((file) => file.endsWith(".json"));
}

/** Every message by its dotted path, with the plural suffix kept. */
function flatten(tree: Tree, prefix = ""): Map<string, string> {
  const messages = new Map<string, string>();
  for (const [key, value] of Object.entries(tree)) {
    const path = prefix + key;
    if (typeof value === "string") messages.set(path, value);
    else flatten(value, `${path}.`).forEach((text, nested) => messages.set(nested, text));
  }
  return messages;
}

/** The key without its plural suffix, and the suffix if it has one. */
function split(path: string): { base: string; category: string | null } {
  const found = PLURAL.exec(path);
  return found ? { base: found[1], category: found[2] } : { base: path, category: null };
}

/** `{{name}}` and `{count}` tokens in a message, without duplicates, sorted. */
function placeholders(text: string): string[] {
  return [...new Set(text.match(/\{\{[^}]+\}\}|\{[a-z]+\}/g) ?? [])].sort();
}

function languages(): string[] {
  return readdirSync(LOCALES, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name !== SOURCE)
    .map((entry) => entry.name);
}

/** The English messages grouped by key without its plural suffix. */
function sourceByBase(file: string): Map<string, string[]> {
  const grouped = new Map<string, string[]>();
  for (const [path, text] of flatten(read(SOURCE, file))) {
    const { base } = split(path);
    grouped.set(base, [...(grouped.get(base) ?? []), text]);
  }
  return grouped;
}

function categoriesOf(language: string): string[] {
  return new Intl.PluralRules(language).resolvedOptions().pluralCategories.slice().sort();
}

for (const language of languages()) {
  test.describe(`the ${language} dictionary`, () => {
    test("has the same files as English", () => {
      expect(namespaces(language)).toEqual(namespaces(SOURCE));
    });

    for (const file of namespaces(SOURCE)) {
      test(`${file} has the keys of English, one per plural form the language needs`, () => {
        const needed = categoriesOf(language);
        const translated = flatten(read(language, file));
        const expected = new Set<string>();
        for (const base of sourceByBase(file).keys()) {
          const isPlural = [...flatten(read(SOURCE, file)).keys()].some(
            (path) => split(path).category !== null && split(path).base === base,
          );
          if (isPlural) needed.forEach((category) => expected.add(`${base}_${category}`));
          else expected.add(base);
        }
        expect([...translated.keys()].sort()).toEqual([...expected].sort());
      });

      test(`${file} keeps the placeholders of English`, () => {
        const translated = flatten(read(language, file));
        for (const [path, text] of translated) {
          const original = sourceByBase(file).get(split(path).base) ?? [];
          const allowed = new Set(original.flatMap(placeholders));
          const used = placeholders(text);
          expect(
            used.filter((token) => !allowed.has(token)),
            path,
          ).toEqual([]);
          if (split(path).category === null) expect(used, path).toEqual(placeholders(original[0]));
        }
      });

      test(`${file} has no empty message`, () => {
        for (const [path, text] of flatten(read(language, file))) {
          expect(text.trim(), path).not.toBe("");
        }
      });
    }
  });
}

test("no message holds the replacement character a broken encoding leaves behind", () => {
  const broken: string[] = [];
  const languages = readdirSync(LOCALES, { withFileTypes: true }).filter((entry) =>
    entry.isDirectory(),
  );
  for (const { name: language } of languages) {
    for (const file of namespaces(language)) {
      flatten(read(language, file)).forEach((text, path) => {
        if (text.includes("�")) broken.push(`${language}/${file}: ${path}`);
      });
    }
  }
  expect(broken).toEqual([]);
});
