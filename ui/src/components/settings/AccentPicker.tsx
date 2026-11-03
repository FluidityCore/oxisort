import { Check, Plus } from "lucide-react";
import { useEffect, useId, useRef } from "react";
import { useTranslation } from "react-i18next";

import {
  applyAppearance,
  COLOR_THEMES,
  THEME_SWATCHES,
  type Appearance,
  type ColorTheme,
} from "@/lib/appearance";
import { cn } from "@/lib/utils";

type AccentPickerProps = {
  appearance: Appearance;
  change: (patch: Partial<Appearance>) => Promise<void>;
};

const NAMED = COLOR_THEMES.filter((theme) => theme !== "custom");

/** The accent as a row of color dots, plus one that opens a color picker for any color. */
export function AccentPicker({ appearance, change }: AccentPickerProps) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <div className="flex flex-col gap-1.5 text-sm">
      <span id={id}>{t("appearance.color_theme.label")}</span>
      <div
        role="radiogroup"
        aria-labelledby={id}
        data-testid="appearance-color_theme"
        className="flex flex-wrap items-center gap-2"
      >
        {NAMED.map((theme) => (
          <Swatch
            key={theme}
            theme={theme}
            label={t(`appearance.color_theme.${theme}`)}
            selected={appearance.color_theme === theme}
            onSelect={() => void change({ color_theme: theme })}
          />
        ))}
        <CustomSwatch appearance={appearance} change={change} />
      </div>
    </div>
  );
}

type SwatchProps = { theme: ColorTheme; label: string; selected: boolean; onSelect: () => void };

function Swatch({ theme, label, selected, onSelect }: SwatchProps) {
  return (
    <button
      type="button"
      role="radio"
      aria-checked={selected}
      aria-label={label}
      title={label}
      onClick={onSelect}
      className={cn(
        "flex size-7 items-center justify-center rounded-full border border-border outline-none focus-visible:ring-2 focus-visible:ring-ring",
        selected && "ring-2 ring-foreground ring-offset-2 ring-offset-card",
      )}
      style={{ backgroundColor: THEME_SWATCHES[theme] }}
    >
      {selected && <Check className="size-4 text-white mix-blend-difference" />}
    </button>
  );
}

const SAVE_DELAY_MS = 400;

/** Shows a picked accent at once, and saves it only once the picking settles. */
function useDebouncedAccent(appearance: Appearance, change: AccentPickerProps["change"]) {
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  return (custom_accent: string) => {
    applyAppearance({ ...appearance, color_theme: "custom", custom_accent });
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(
      () => void change({ color_theme: "custom", custom_accent }),
      SAVE_DELAY_MS,
    );
  };
}

/** Previews while the color is dragged and saves once it settles, so dragging isn't many saves. */
function CustomSwatch({ appearance, change }: AccentPickerProps) {
  const { t } = useTranslation();
  const pick = useDebouncedAccent(appearance, change);
  const selected = appearance.color_theme === "custom";
  return (
    <label
      title={t("appearance.custom_accent.label")}
      className={cn(
        "relative flex size-7 cursor-pointer items-center justify-center rounded-full border border-border focus-within:ring-2 focus-within:ring-ring",
        selected && "ring-2 ring-foreground ring-offset-2 ring-offset-card",
      )}
      style={{
        background: selected
          ? appearance.custom_accent
          : "conic-gradient(red, yellow, lime, cyan, blue, magenta, red)",
      }}
    >
      <input
        type="color"
        aria-label={t("appearance.custom_accent.label")}
        data-testid="appearance-custom_accent"
        value={appearance.custom_accent}
        onChange={(event) => pick(event.target.value)}
        className="absolute inset-0 cursor-pointer opacity-0"
      />
      {selected ? (
        <Check className="size-4 text-white mix-blend-difference" />
      ) : (
        <Plus className="size-4 text-white drop-shadow" />
      )}
    </label>
  );
}
