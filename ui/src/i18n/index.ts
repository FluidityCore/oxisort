import i18n from "i18next";
import { initReactI18next } from "react-i18next";

import { en } from "./locales/en";
import { es } from "./locales/es";

export const resources = {
  en: { translation: en },
  es: { translation: es },
};

export type Language = keyof typeof resources;

export const LANGUAGES = Object.keys(resources) as Language[];

const DEFAULT_LANGUAGE: Language = "en";

export function isLanguage(value: string | null | undefined): value is Language {
  return LANGUAGES.some((language) => language === value);
}

/** The first of the system's preferred languages that the app is translated into. */
export function systemLanguage(): Language {
  for (const tag of navigator.languages) {
    const code = tag.toLowerCase().split("-")[0];
    if (isLanguage(code)) return code;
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
