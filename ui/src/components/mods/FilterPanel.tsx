import { SlidersHorizontal } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { FilterToggle } from "@/components/mods/FilterToggle";
import { Button } from "@/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { MOD_COLORS, swatch } from "@/lib/modColors";
import {
  NO_COLOR,
  NO_FILTER,
  panelFilterCount,
  type ModFilter,
  type TagMode,
  type TypeFilter,
} from "@/lib/modFilter";

type FilterPanelProps = {
  /** Every tag in use, to choose from. */
  tags: string[];
  /** Whether the game says which mods have code; without it there is no type filter. */
  types: boolean;
  filter: ModFilter;
  onChange: (filter: ModFilter) => void;
};

const TYPES: TypeFilter[] = ["all", "code", "data"];
const TAG_MODES: TagMode[] = ["any", "all"];

/** The advanced filters (type, tags, color) and whether filtered mods hide or dim, in a popover. */
export function FilterPanel({ tags, types, filter, onChange }: FilterPanelProps) {
  const { t } = useTranslation();
  const active = panelFilterCount(filter);
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          variant={active > 0 ? "secondary" : "ghost"}
          size="xs"
          aria-label={t("mods.filter.panel.open")}
          title={t("mods.filter.panel.open")}
        >
          <SlidersHorizontal />
          {active > 0 && <span data-testid="panel-filter-count">({active})</span>}
        </Button>
      </PopoverTrigger>
      <PopoverContent aria-label={t("mods.filter.panel.title")} className="flex flex-col gap-3">
        {types && <TypeSection filter={filter} onChange={onChange} />}
        <TagsSection tags={tags} filter={filter} onChange={onChange} />
        <ColorSection filter={filter} onChange={onChange} />
        <DisplaySection filter={filter} onChange={onChange} />
        <Button
          variant="ghost"
          size="xs"
          className="self-start"
          disabled={active === 0}
          onClick={() =>
            onChange({
              ...filter,
              type: NO_FILTER.type,
              tags: NO_FILTER.tags,
              untagged: NO_FILTER.untagged,
              colors: NO_FILTER.colors,
            })
          }
        >
          {t("mods.filter.panel.clear")}
        </Button>
      </PopoverContent>
    </Popover>
  );
}

type SectionProps = Pick<FilterPanelProps, "filter" | "onChange">;

function Section(props: { title: string; children: ReactNode }) {
  return (
    <div role="group" aria-label={props.title} className="flex flex-col gap-1">
      <h3 className="text-xs font-medium text-muted-foreground">{props.title}</h3>
      <div className="flex flex-wrap gap-1">{props.children}</div>
    </div>
  );
}

function TypeSection({ filter, onChange }: SectionProps) {
  const { t } = useTranslation();
  return (
    <Section title={t("mods.filter.panel.type")}>
      {TYPES.map((type) => (
        <FilterToggle
          key={type}
          on={filter.type === type}
          onClick={() => onChange({ ...filter, type })}
        >
          {t(`mods.filter.panel.types.${type}`)}
        </FilterToggle>
      ))}
    </Section>
  );
}

function TagsSection({ tags, filter, onChange }: SectionProps & { tags: string[] }) {
  const { t } = useTranslation();
  const toggleTag = (tag: string) =>
    onChange({
      ...filter,
      tags: filter.tags.includes(tag)
        ? filter.tags.filter((other) => other !== tag)
        : [...filter.tags, tag],
    });
  return (
    <Section title={t("mods.filter.panel.tags")}>
      <FilterToggle
        on={filter.untagged}
        onClick={() => onChange({ ...filter, untagged: !filter.untagged })}
      >
        {t("mods.filter.panel.untagged")}
      </FilterToggle>
      {tags.map((tag) => (
        <FilterToggle key={tag} on={filter.tags.includes(tag)} onClick={() => toggleTag(tag)}>
          {tag}
        </FilterToggle>
      ))}
      {tags.length === 0 && (
        <span className="text-xs text-muted-foreground">{t("mods.filter.panel.noTagsYet")}</span>
      )}
      <div role="group" aria-label={t("mods.filter.panel.tagMode")} className="flex w-full gap-1">
        {TAG_MODES.map((tagMode) => (
          <FilterToggle
            key={tagMode}
            on={filter.tagMode === tagMode}
            title={t(`mods.filter.panel.tagModes.${tagMode}Title`)}
            onClick={() => onChange({ ...filter, tagMode })}
          >
            {t(`mods.filter.panel.tagModes.${tagMode}`)}
          </FilterToggle>
        ))}
      </div>
    </Section>
  );
}

function ColorSection({ filter, onChange }: SectionProps) {
  const { t } = useTranslation();
  const toggleColor = (color: string) =>
    onChange({
      ...filter,
      colors: filter.colors.includes(color)
        ? filter.colors.filter((other) => other !== color)
        : [...filter.colors, color],
    });
  return (
    <Section title={t("mods.filter.panel.color")}>
      {MOD_COLORS.map((color) => (
        <button
          key={color}
          type="button"
          aria-label={t("mods.filter.panel.colorOption", { color: t(`mods.colors.${color}`) })}
          aria-pressed={filter.colors.includes(color)}
          onClick={() => toggleColor(color)}
          style={{ backgroundColor: swatch(color) }}
          className="size-5 rounded-full border border-background ring-offset-1 ring-offset-background outline-none focus-visible:ring-2 focus-visible:ring-ring aria-pressed:ring-2 aria-pressed:ring-foreground"
        />
      ))}
      <FilterToggle on={filter.colors.includes(NO_COLOR)} onClick={() => toggleColor(NO_COLOR)}>
        {t("mods.filter.panel.noColor")}
      </FilterToggle>
    </Section>
  );
}

function DisplaySection({ filter, onChange }: SectionProps) {
  const { t } = useTranslation();
  return (
    <Section title={t("mods.filter.panel.display")}>
      <FilterToggle on={filter.hide} onClick={() => onChange({ ...filter, hide: true })}>
        {t("mods.filter.panel.hide")}
      </FilterToggle>
      <FilterToggle on={!filter.hide} onClick={() => onChange({ ...filter, hide: false })}>
        {t("mods.filter.panel.dim")}
      </FilterToggle>
    </Section>
  );
}
