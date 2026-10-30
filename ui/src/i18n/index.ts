import i18n from "i18next";
import { initReactI18next } from "react-i18next";

import { isLanguage, matchLanguage, type Language } from "./languages";
import { en } from "./locales/en";
import { de } from "./locales/de";
import { es } from "./locales/es";
import { fr } from "./locales/fr";
import { ja } from "./locales/ja";
import { ko } from "./locales/ko";
import { ptBR } from "./locales/pt-BR";
import { ru } from "./locales/ru";
import { tr } from "./locales/tr";
import { zhCN } from "./locales/zh-CN";
import { zhTW } from "./locales/zh-TW";

export const resources = {
  en: { translation: en },
  es: { translation: es },
  de: { translation: de },
  fr: { translation: fr },
  "pt-BR": { translation: ptBR },
  ru: { translation: ru },
  "zh-CN": { translation: zhCN },
  "zh-TW": { translation: zhTW },
  ja: { translation: ja },
  ko: { translation: ko },
  tr: { translation: tr },
} satisfies Record<Language, unknown>;

export { isLanguage, LANGUAGE_NAMES, LANGUAGES, type Language } from "./languages";

const DEFAULT_LANGUAGE: Language = "en";

/** The first of the system's preferred languages that the app is translated into. */
export function systemLanguage(): Language {
  for (const tag of navigator.languages) {
    const found = matchLanguage(tag);
    if (found) return found;
  }
  return DEFAULT_LANGUAGE;
}

/** `null` (or a language the app doesn't know) follows the system. */
export function resolveLanguage(choice: string | null | undefined): Language {
  return isLanguage(choice) ? choice : systemLanguage();
}

/** Sets the language the interface is shown in; open screens update without a restart. */
export async function applyLanguage(choice: string | null | undefined): Promise<void> {
  await i18n.changeLanguage(resolveLanguage(choice));
}

export async function initI18n(choice: string | null | undefined): Promise<void> {
  i18n.on("languageChanged", (language) => {
    document.documentElement.lang = language;
  });
  await i18n.use(initReactI18next).init({
    resources,
    lng: resolveLanguage(choice),
    fallbackLng: DEFAULT_LANGUAGE,
    interpolation: { escapeValue: false },
  });
  document.documentElement.lang = i18n.language;
}
