import { Monitor, Moon, RotateCcw, Sun } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { AccentPicker } from "@/components/settings/AccentPicker";
import { AppearancePreview } from "@/components/settings/AppearancePreview";
import { Segmented, StepSlider } from "@/components/settings/appearanceControls";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useAppearance } from "@/hooks/useAppearance";
import {
  BACKDROP_STRENGTHS,
  CORNERS,
  DEFAULT_APPEARANCE,
  DENSITIES,
  FONT_FAMILIES,
  FONT_SIZES,
  UI_SCALES,
  type Appearance,
  type Corners,
  type Density,
  type FontFamily,
} from "@/lib/appearance";

interface ChoicesProps {
  appearance: Appearance;
  change: (patch: Partial<Appearance>) => Promise<void>;
}

/** The look of the whole app, in cards that share one saved appearance. */
export function AppearanceSections() {
  const { t } = useTranslation();
  const choices = useAppearance();
  return (
    <>
      <AppearanceCard
        id="preview"
        title={t("appearance.preview.title")}
        action={<Reset {...choices} />}
        wide
      >
        <AppearancePreview />
      </AppearanceCard>
      <hr className="col-span-full border-border" />
      <AppearanceCard id="theme" title={t("appearance.groups.theme")}>
        <ThemeChoices {...choices} />
      </AppearanceCard>
      <AppearanceCard id="text" title={t("appearance.groups.text")}>
        <FontChoices {...choices} />
      </AppearanceCard>
      <AppearanceCard
        id="layout"
        title={t("appearance.groups.layout")}
        help={t("appearance.groups.layoutHelp")}
      >
        <LayoutChoices {...choices} />
      </AppearanceCard>
      <AppearanceCard id="effects" title={t("appearance.groups.effects")}>
        <EffectChoices {...choices} />
      </AppearanceCard>
    </>
  );
}

type CardProps = {
  id: string;
  title: string;
  help?: string;
  action?: ReactNode;
  wide?: boolean;
  children: ReactNode;
};

function AppearanceCard({ id, title, help, action, wide = false, children }: CardProps) {
  return (
    <section
      aria-labelledby={`settings-appearance-${id}`}
      className={`flex flex-col gap-4 ${wide ? "col-span-full" : ""}`}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex flex-col gap-1">
          <h3 id={`settings-appearance-${id}`} className="text-sm font-medium">
            {title}
          </h3>
          {help && <p className="text-sm text-muted-foreground">{help}</p>}
        </div>
        {action}
      </div>
      {children}
    </section>
  );
}

function Reset({ change }: ChoicesProps) {
  const { t } = useTranslation();
  return (
    <Button variant="ghost" size="sm" onClick={() => void change(DEFAULT_APPEARANCE)}>
      <RotateCcw /> {t("appearance.reset")}
    </Button>
  );
}

const THEME_ICONS = { system: <Monitor />, light: <Sun />, dark: <Moon /> };

function ThemeChoices({ appearance, change }: ChoicesProps) {
  const { t } = useTranslation();
  return (
    <>
      <Segmented
        field="theme_mode"
        label={t("appearance.theme_mode.label")}
        options={(["light", "dark", "system"] as const).map((value) => ({
          value,
          label: t(`appearance.theme_mode.${value}`),
          icon: THEME_ICONS[value],
        }))}
        value={appearance.theme_mode}
        onChange={(theme_mode) => void change({ theme_mode })}
      />
      <AccentPicker appearance={appearance} change={change} />
    </>
  );
}

const FONT_SAMPLES: Record<FontFamily, string> = {
  default: '"Geist Variable", sans-serif',
  system: "system-ui, sans-serif",
  serif: "Georgia, serif",
  mono: "ui-monospace, Consolas, monospace",
};

function FontChoices({ appearance, change }: ChoicesProps) {
  const { t } = useTranslation();
  return (
    <>
      <Segmented
        field="font_family"
        label={t("appearance.font_family.label")}
        options={FONT_FAMILIES.map((value) => ({
          value,
          label: t(`appearance.font_family.${value}`),
          icon: (
            <span className="text-base leading-none" style={{ fontFamily: FONT_SAMPLES[value] }}>
              Aa
            </span>
          ),
        }))}
        value={appearance.font_family}
        onChange={(font_family) => void change({ font_family })}
      />
      <StepSlider
        field="font_size"
        label={t("appearance.font_size.label")}
        options={FONT_SIZES.map((value) => ({ value, label: t(`appearance.font_size.${value}`) }))}
        value={appearance.font_size}
        onChange={(font_size) => void change({ font_size })}
      />
    </>
  );
}

/** Three bars spaced as tight as the density they stand for. */
function DensityIcon({ density }: { density: Density }) {
  const gap = { compact: "gap-0.5", comfortable: "gap-1", spacious: "gap-1.5" }[density];
  return (
    <span className={`flex w-6 flex-col ${gap}`} aria-hidden="true">
      {[0, 1, 2].map((bar) => (
        <span key={bar} className="h-0.5 rounded-full bg-current" />
      ))}
    </span>
  );
}

/** A square with the corner radius it stands for. */
function CornersIcon({ corners }: { corners: Corners }) {
  const radius = { sharp: "rounded-[1px]", rounded: "rounded-[4px]", round: "rounded-[8px]" }[
    corners
  ];
  return <span className={`size-4 border-2 border-current ${radius}`} aria-hidden="true" />;
}

function LayoutChoices({ appearance, change }: ChoicesProps) {
  const { t } = useTranslation();
  return (
    <>
      <StepSlider
        field="ui_scale"
        label={t("appearance.ui_scale.label")}
        options={UI_SCALES.map((value) => ({ value, label: t(`appearance.ui_scale.${value}`) }))}
        value={appearance.ui_scale}
        onChange={(ui_scale) => void change({ ui_scale })}
      />
      <Segmented
        field="density"
        label={t("appearance.density.label")}
        options={DENSITIES.map((value) => ({
          value,
          label: t(`appearance.density.${value}`),
          icon: <DensityIcon density={value} />,
        }))}
        value={appearance.density}
        onChange={(density) => void change({ density })}
      />
      <Segmented
        field="corners"
        label={t("appearance.corners.label")}
        options={CORNERS.map((value) => ({
          value,
          label: t(`appearance.corners.${value}`),
          icon: <CornersIcon corners={value} />,
        }))}
        value={appearance.corners}
        onChange={(corners) => void change({ corners })}
      />
    </>
  );
}

function EffectChoices({ appearance, change }: ChoicesProps) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-3">
        <Toggle
          field="game_backdrop"
          label={t("appearance.game_backdrop.label")}
          help={t("appearance.game_backdrop.help")}
          checked={appearance.game_backdrop}
          onChange={(game_backdrop) => void change({ game_backdrop })}
        />
        {appearance.game_backdrop && (
          <Segmented
            field="backdrop_strength"
            label={t("appearance.backdrop_strength.label")}
            options={BACKDROP_STRENGTHS.map((value) => ({
              value,
              label: t(`appearance.backdrop_strength.${value}`),
            }))}
            value={appearance.backdrop_strength}
            onChange={(backdrop_strength) => void change({ backdrop_strength })}
          />
        )}
      </div>
      <Toggle
        field="reduce_motion"
        label={t("appearance.reduce_motion.label")}
        help={t("appearance.reduce_motion.help")}
        checked={appearance.reduce_motion}
        onChange={(reduce_motion) => void change({ reduce_motion })}
      />
    </div>
  );
}

type ToggleProps = {
  field: string;
  label: string;
  help: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
};

function Toggle({ field, label, help, checked, onChange }: ToggleProps) {
  return (
    <label className="flex items-start gap-2 text-sm">
      <Checkbox
        className="mt-0.5"
        data-testid={`appearance-${field}`}
        checked={checked}
        onCheckedChange={(next) => onChange(next === true)}
      />
      <span className="flex flex-col gap-0.5">
        {label}
        <span className="text-muted-foreground">{help}</span>
      </span>
    </label>
  );
}
