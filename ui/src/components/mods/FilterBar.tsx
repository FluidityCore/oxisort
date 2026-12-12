import {
  BadgeCheck,
  CalendarClock,
  CloudDownload,
  HardDrive,
  OctagonX,
  TriangleAlert,
  Tags,
  X,
  type LucideIcon,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { FilterPanel } from "@/components/mods/FilterPanel";
import { FilterToggle as Toggle } from "@/components/mods/FilterToggle";
import { Button } from "@/components/ui/button";
import { countFilterIssues } from "@/components/mods/filterBarCounts";
import { isFiltering, NO_FILTER, type ModFilter } from "@/lib/modFilter";
import { sourceLabel } from "@/lib/sourceLabel";
import type { IssuesById } from "@/lib/types";

type FilterBarProps = {
  sources: string[];
  tags: string[];
  /** Whether the game says which mods have code, for the type filter. */
  types: boolean;
  issues: IssuesById;
  filter: ModFilter;
  recentDays: number;
  onChange: (filter: ModFilter) => void;
};

const SOURCE_ICONS: Record<string, LucideIcon | undefined> = {
  official: BadgeCheck,
  local: HardDrive,
  workshop: CloudDownload,
};

/** Toggle buttons that narrow either mod list by source, issues and recent updates. */
export function FilterBar({
  sources,
  tags,
  types,
  issues,
  filter,
  recentDays,
  onChange,
}: FilterBarProps) {
  const { t } = useTranslation();
  const counts = countFilterIssues(issues);
  return (
    <div
      className="flex min-w-0 items-center gap-1 overflow-x-auto border-b px-2 py-1"
      role="group"
      aria-label={t("mods.filter.label")}
    >
      <SourceFilters sources={sources} filter={filter} onChange={onChange} />
      <IssueFilters counts={counts} filter={filter} onChange={onChange} />
      <VersionFilter issues={issues} filter={filter} onChange={onChange} />
      <RecentFilter filter={filter} recentDays={recentDays} onChange={onChange} />
      <AdvancedFilter tags={tags} types={types} filter={filter} onChange={onChange} />
      <ClearFilters filter={filter} onChange={onChange} />
    </div>
  );
}

function VersionFilter({
  issues,
  filter,
  onChange,
}: Pick<FilterBarProps, "issues" | "filter" | "onChange">) {
  const { t } = useTranslation();
  const count = Object.values(issues).filter((list) =>
    list.some((issue) => issue.kind === "UnsupportedVersion"),
  ).length;
  if (!count && filter.issues !== "versions") return null;
  return (
    <Toggle
      on={filter.issues === "versions"}
      title={t("instances.separate.unsupported")}
      onClick={() =>
        onChange({ ...filter, issues: filter.issues === "versions" ? "all" : "versions" })
      }
    >
      <Tags className="text-warning" aria-hidden="true" />
      <span className="sr-only">{t("instances.separate.unsupported")}</span>
      <span>{count}</span>
    </Toggle>
  );
}

function RecentFilter({
  filter,
  recentDays,
  onChange,
}: Pick<FilterBarProps, "filter" | "recentDays" | "onChange">) {
  const { t } = useTranslation();
  return (
    <div
      role="group"
      aria-label={t("mods.filter.recentGroup")}
      className="flex shrink-0 items-center border-l pl-1"
    >
      <Toggle
        on={filter.recent}
        title={t("mods.filter.recentTitle", { days: recentDays })}
        onClick={() => onChange({ ...filter, recent: !filter.recent })}
      >
        <CalendarClock aria-hidden="true" />
        <span className="sr-only">{t("mods.filter.recent")}</span>
      </Toggle>
    </div>
  );
}

function AdvancedFilter({
  tags,
  types,
  filter,
  onChange,
}: Pick<FilterBarProps, "tags" | "types" | "filter" | "onChange">) {
  return (
    <div className="flex shrink-0 items-center border-l pl-1">
      <FilterPanel tags={tags} types={types} filter={filter} onChange={onChange} />
    </div>
  );
}

function ClearFilters({ filter, onChange }: Pick<FilterBarProps, "filter" | "onChange">) {
  const { t } = useTranslation();
  if (!isFiltering(filter)) return null;
  return (
    <Button
      variant="ghost"
      size="icon-xs"
      className="ml-auto"
      aria-label={t("mods.filter.clearAll")}
      title={t("mods.filter.clearAll")}
      onClick={() => onChange({ ...NO_FILTER })}
    >
      <X aria-hidden="true" />
    </Button>
  );
}

function SourceFilters({
  sources,
  filter,
  onChange,
}: Pick<FilterBarProps, "sources" | "filter" | "onChange">) {
  const { t } = useTranslation();
  return (
    <div
      role="group"
      aria-label={t("mods.filter.sources")}
      className="flex shrink-0 items-center gap-1"
    >
      {sources.map((source) => (
        <SourceToggle key={source} source={source} filter={filter} onChange={onChange} />
      ))}
    </div>
  );
}

function SourceToggle({
  source,
  filter,
  onChange,
}: {
  source: string;
  filter: ModFilter;
  onChange: FilterBarProps["onChange"];
}) {
  const Icon = SOURCE_ICONS[source];
  return (
    <Toggle
      on={filter.sources.includes(source)}
      title={sourceLabel(source)}
      onClick={() => onChange({ ...filter, sources: toggleValue(filter.sources, source) })}
    >
      {Icon && <Icon className="sm:hidden" aria-hidden="true" />}
      <span className={Icon ? "sr-only sm:not-sr-only" : undefined}>{sourceLabel(source)}</span>
    </Toggle>
  );
}

function IssueFilters({
  counts,
  filter,
  onChange,
}: {
  counts: { errors: number; warnings: number };
  filter: ModFilter;
  onChange: FilterBarProps["onChange"];
}) {
  const { t } = useTranslation();
  const toggle = (kind: "errors" | "warnings") =>
    onChange({ ...filter, issues: filter.issues === kind ? "all" : kind });
  return (
    <div
      role="group"
      aria-label={t("mods.filter.problems")}
      className="flex shrink-0 items-center gap-1 border-l pl-1"
    >
      <IssueToggle
        kind="errors"
        count={counts.errors}
        active={filter.issues === "errors"}
        onClick={() => toggle("errors")}
      />
      <IssueToggle
        kind="warnings"
        count={counts.warnings}
        active={filter.issues === "warnings"}
        onClick={() => toggle("warnings")}
      />
    </div>
  );
}

function IssueToggle({
  kind,
  count,
  active,
  onClick,
}: {
  kind: "errors" | "warnings";
  count: number;
  active: boolean;
  onClick: () => void;
}) {
  const { t } = useTranslation();
  const Icon = kind === "errors" ? OctagonX : TriangleAlert;
  return (
    <Toggle on={active} title={t(`mods.filter.${kind}`)} onClick={onClick}>
      <Icon
        aria-hidden="true"
        className={kind === "errors" ? "text-destructive" : "text-warning"}
      />
      <span className="sr-only">{t(`mods.filter.${kind}`)}</span>
      <span aria-label={t("mods.filter.issueCount", { total: count })}>{count}</span>
    </Toggle>
  );
}

function toggleValue(values: string[], value: string): string[] {
  return values.includes(value) ? values.filter((item) => item !== value) : [...values, value];
}
