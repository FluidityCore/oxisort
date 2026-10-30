import { useTranslation } from "react-i18next";

import { FilterPanel } from "@/components/mods/FilterPanel";
import { FilterToggle as Toggle } from "@/components/mods/FilterToggle";
import type { IssueFilter, ModFilter } from "@/lib/modFilter";
import { sourceLabel } from "@/lib/sourceLabel";

type FilterBarProps = {
  sources: string[];
  /** Every tag in use, for the filter panel. */
  tags: string[];
  filter: ModFilter;
  /** How many days back "recently updated" reaches. */
  recentDays: number;
  onChange: (filter: ModFilter) => void;
};

/** Toggle buttons that narrow a mod list by source, issues and recent updates, and the advanced filter panel. */
export function FilterBar({ sources, tags, filter, recentDays, onChange }: FilterBarProps) {
  const { t } = useTranslation();
  const toggleSource = (source: string) =>
    onChange({
      ...filter,
      sources: filter.sources.includes(source)
        ? filter.sources.filter((s) => s !== source)
        : [...filter.sources, source],
    });
  const toggleIssues = (issues: IssueFilter) =>
    onChange({ ...filter, issues: filter.issues === issues ? "all" : issues });

  return (
    <div
      className="flex flex-wrap gap-1 border-b px-2 py-1"
      role="group"
      aria-label={t("mods.filter.label")}
    >
      {sources.map((source) => (
        <Toggle
          key={source}
          on={filter.sources.includes(source)}
          onClick={() => toggleSource(source)}
        >
          {sourceLabel(source)}
        </Toggle>
      ))}
      <Toggle on={filter.issues === "errors"} onClick={() => toggleIssues("errors")}>
        {t("mods.filter.errors")}
      </Toggle>
      <Toggle on={filter.issues === "warnings"} onClick={() => toggleIssues("warnings")}>
        {t("mods.filter.warnings")}
      </Toggle>
      <Toggle
        on={filter.recent}
        title={t("mods.filter.recentTitle", { days: recentDays })}
        onClick={() => onChange({ ...filter, recent: !filter.recent })}
      >
        {t("mods.filter.recent")}
      </Toggle>
      <FilterPanel tags={tags} filter={filter} onChange={onChange} />
    </div>
  );
}
