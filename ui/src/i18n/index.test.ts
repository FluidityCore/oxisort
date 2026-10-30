import { expect, test } from "@playwright/test";

import { LANGUAGE_NAMES, LANGUAGES, matchLanguage } from "./languages";

test("every language is named in itself", () => {
  expect(Object.keys(LANGUAGE_NAMES).sort()).toEqual([...LANGUAGES].sort());
});

test("a system language tag finds the language the app has for it", () => {
  expect(matchLanguage("en-US")).toBe("en");
  expect(matchLanguage("es-MX")).toBe("es");
  expect(matchLanguage("de-AT")).toBe("de");
  expect(matchLanguage("pt-BR")).toBe("pt-BR");
  expect(matchLanguage("pt-PT")).toBe("pt-BR");
  expect(matchLanguage("pt")).toBe("pt-BR");
  expect(matchLanguage("zh-CN")).toBe("zh-CN");
  expect(matchLanguage("zh-Hans-CN")).toBe("zh-CN");
  expect(matchLanguage("zh-TW")).toBe("zh-TW");
  expect(matchLanguage("zh-Hant-TW")).toBe("zh-TW");
  expect(matchLanguage("zh-HK")).toBe("zh-TW");
  expect(matchLanguage("zh")).toBe("zh-CN");
  expect(matchLanguage("ja-JP")).toBe("ja");
  expect(matchLanguage("fr-CA")).toBe("fr");
});

test("a tag of a language the app lacks matches nothing", () => {
  expect(matchLanguage("it-IT")).toBeNull();
  expect(matchLanguage("")).toBeNull();
});
