import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { RECENT_DAYS, type IssueFilter, type ModFilter } from "@/lib/modFilter";

type FilterBarProps = {
  sources: string[];
  filter: ModFilter;
  onChange: (filter: ModFilter) => void;
};

/** Toggle buttons that narrow a mod list by source, issues and recent updates. */
export function FilterBar({ sources, filter, onChange }: FilterBarProps) {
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
          {source}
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
        title={t("mods.filter.recentTitle", { days: RECENT_DAYS })}
        onClick={() => onChange({ ...filter, recent: !filter.recent })}
      >
        {t("mods.filter.recent")}
      </Toggle>
    </div>
  );
}

type ToggleProps = {
  on: boolean;
  onClick: () => void;
  title?: string;
  children: React.ReactNode;
};

function Toggle({ on, onClick, title, children }: ToggleProps) {
  return (
    <Button
      variant={on ? "secondary" : "ghost"}
      size="xs"
      title={title}
      aria-pressed={on}
      onClick={onClick}
    >
      {children}
    </Button>
  );
}
