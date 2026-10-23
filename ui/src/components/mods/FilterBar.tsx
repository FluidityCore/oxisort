import { Button } from "@/components/ui/button";
import type { IssueFilter, ModFilter } from "@/lib/modFilter";

type FilterBarProps = {
  sources: string[];
  filter: ModFilter;
  onChange: (filter: ModFilter) => void;
};

/** Toggle buttons that narrow a mod list by source and by issues. */
export function FilterBar({ sources, filter, onChange }: FilterBarProps) {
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
    <div className="flex flex-wrap gap-1 border-b px-2 py-1" role="group" aria-label="Filters">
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
        Errors
      </Toggle>
      <Toggle on={filter.issues === "warnings"} onClick={() => toggleIssues("warnings")}>
        Warnings
      </Toggle>
    </div>
  );
}

type ToggleProps = { on: boolean; onClick: () => void; children: React.ReactNode };

function Toggle({ on, onClick, children }: ToggleProps) {
  return (
    <Button variant={on ? "secondary" : "ghost"} size="xs" aria-pressed={on} onClick={onClick}>
      {children}
    </Button>
  );
}
