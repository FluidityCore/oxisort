/** Each language the interface is translated into, named in itself so it can be found whatever the current one is. */
export const LANGUAGE_NAMES = {
  en: "English",
  es: "Español",
  de: "Deutsch",
  fr: "Français",
  "pt-BR": "Português (Brasil)",
  ru: "Русский",
  "zh-CN": "简体中文",
  "zh-TW": "繁體中文",
  ja: "日本語",
  ko: "한국어",
  tr: "Türkçe",
};

export type Language = keyof typeof LANGUAGE_NAMES;

export const LANGUAGES = Object.keys(LANGUAGE_NAMES) as Language[];

/** Language tags that stand for a language the app has under another tag. */
const ALIASES: Record<string, Language> = {
  pt: "pt-BR",
  "pt-pt": "pt-BR",
  zh: "zh-CN",
  "zh-hans": "zh-CN",
  "zh-sg": "zh-CN",
  "zh-hant": "zh-TW",
  "zh-hk": "zh-TW",
  "zh-mo": "zh-TW",
};

export function isLanguage(value: string | null | undefined): value is Language {
  return LANGUAGES.some((language) => language === value);
}

/** The language the app has for a BCP 47 tag such as `pt-PT` or `zh-Hant-TW`, if any. */
export function matchLanguage(tag: string): Language | null {
  const parts = tag.toLowerCase().split("-");
  for (let length = parts.length; length > 0; length--) {
    const prefix = parts.slice(0, length).join("-");
    const found = LANGUAGES.find((language) => language.toLowerCase() === prefix);
    if (found) return found;
    if (prefix in ALIASES) return ALIASES[prefix];
  }
  return null;
}
