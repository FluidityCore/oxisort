import { useTranslation } from "react-i18next";

import { useAppearance } from "@/hooks/useAppearance";
import {
  COLOR_THEMES,
  FONT_FAMILIES,
  FONT_SIZES,
  THEME_MODES,
  THEME_SWATCHES,
  type Appearance,
} from "@/lib/appearance";

const SELECT =
  "h-8 w-full rounded-lg border border-input bg-transparent px-2.5 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30";
const OPTION = "bg-background text-foreground";

interface ChoiceProps<T extends string> {
  field: string;
  label: string;
  options: { value: T; label: string }[];
  value: T;
  onChange: (value: T) => void;
  /** A color shown beside the select, for choices that are colors. */
  swatch?: string;
}

function Choice<T extends string>({
  field,
  label,
  options,
  value,
  onChange,
  swatch,
}: ChoiceProps<T>) {
  return (
    <label className="flex flex-col gap-1 text-sm">
      {label}
      <span className="flex items-center gap-2">
        {swatch && (
          <span
            aria-hidden
            data-testid={`appearance-${field}-swatch`}
            className="size-4 shrink-0 rounded-full border border-border"
            style={{ backgroundColor: swatch }}
          />
        )}
        <select
          aria-label={label}
          data-testid={`appearance-${field}`}
          value={value}
          onChange={(event) => onChange(event.target.value as T)}
          className={SELECT}
        >
          {options.map((option) => (
            <option key={option.value} value={option.value} className={OPTION}>
              {option.label}
            </option>
          ))}
        </select>
      </span>
    </label>
  );
}

interface ChoicesProps {
  appearance: Appearance;
  change: (patch: Partial<Appearance>) => Promise<void>;
}

function ThemeChoices({ appearance, change }: ChoicesProps) {
  const { t } = useTranslation();
  return (
    <>
      <Choice
        field="theme_mode"
        label={t("appearance.theme_mode.label")}
        options={THEME_MODES.map((value) => ({
          value,
          label: t(`appearance.theme_mode.${value}`),
        }))}
        value={appearance.theme_mode}
        onChange={(theme_mode) => void change({ theme_mode })}
      />
      <Choice
        field="color_theme"
        label={t("appearance.color_theme.label")}
        options={COLOR_THEMES.map((value) => ({
          value,
          label: t(`appearance.color_theme.${value}`),
        }))}
        value={appearance.color_theme}
        swatch={THEME_SWATCHES[appearance.color_theme]}
        onChange={(color_theme) => void change({ color_theme })}
      />
    </>
  );
}

function FontChoices({ appearance, change }: ChoicesProps) {
  const { t } = useTranslation();
  return (
    <>
      <Choice
        field="font_family"
        label={t("appearance.font_family.label")}
        options={FONT_FAMILIES.map((value) => ({
          value,
          label: t(`appearance.font_family.${value}`),
        }))}
        value={appearance.font_family}
        onChange={(font_family) => void change({ font_family })}
      />
      <Choice
        field="font_size"
        label={t("appearance.font_size.label")}
        options={FONT_SIZES.map((value) => ({
          value,
          label: t(`appearance.font_size.${value}`),
        }))}
        value={appearance.font_size}
        onChange={(font_size) => void change({ font_size })}
      />
    </>
  );
}

/** App-wide look: light or dark, accent colors, font and font size; applies as soon as it is picked. */
export function AppearanceSection() {
  const { t } = useTranslation();
  const choices = useAppearance();
  return (
    <section aria-labelledby="settings-appearance" className="flex flex-col gap-2">
      <h3 id="settings-appearance" className="text-sm font-medium">
        {t("appearance.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("appearance.description")}</p>
      <div className="grid grid-cols-2 gap-3">
        <ThemeChoices {...choices} />
        <FontChoices {...choices} />
      </div>
    </section>
  );
}
