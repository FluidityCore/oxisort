import { useTranslation } from "react-i18next";

import { useLanguage } from "@/hooks/useLanguage";
import { LANGUAGES } from "@/i18n";

const SYSTEM = "system";

const OPTION = "bg-background text-foreground";

/** Each language is named in itself, so it can be found whatever the current one is. */
const NAMES = { en: "English", es: "Español" } satisfies Record<(typeof LANGUAGES)[number], string>;

/** App-wide language of the interface; applies as soon as it is picked. */
export function LanguageSection() {
  const { t } = useTranslation();
  const { choice, change } = useLanguage();
  return (
    <section aria-labelledby="settings-language" className="flex flex-col gap-2">
      <h3 id="settings-language" className="text-sm font-medium">
        {t("language.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("language.description")}</p>
      <select
        aria-label={t("language.title")}
        value={choice ?? SYSTEM}
        onChange={(event) => void change(event.target.value === SYSTEM ? null : event.target.value)}
        className="h-8 w-full rounded-lg border border-input bg-transparent px-2.5 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
      >
        <option value={SYSTEM} className={OPTION}>
          {t("language.system")}
        </option>
        {LANGUAGES.map((language) => (
          <option key={language} value={language} className={OPTION}>
            {NAMES[language]}
          </option>
        ))}
      </select>
    </section>
  );
}
