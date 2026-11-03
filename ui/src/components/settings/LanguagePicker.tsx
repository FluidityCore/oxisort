import { useTranslation } from "react-i18next";

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useLanguage } from "@/hooks/useLanguage";
import { LANGUAGE_NAMES, LANGUAGES, systemLanguage } from "@/i18n";

const SYSTEM = "system";

/** App-wide language of the interface, each one named in itself; applies as soon as it is picked. */
export function LanguagePicker() {
  const { t } = useTranslation();
  const { choice, change } = useLanguage();
  return (
    <Select
      value={choice ?? SYSTEM}
      onValueChange={(next) => void change(next === SYSTEM ? null : next)}
    >
      <SelectTrigger aria-label={t("language.title")} className="w-full max-w-sm">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value={SYSTEM}>
          {t("language.systemOption", { language: LANGUAGE_NAMES[systemLanguage()] })}
        </SelectItem>
        {LANGUAGES.map((language) => (
          <SelectItem key={language} value={language} lang={language}>
            {LANGUAGE_NAMES[language]}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
