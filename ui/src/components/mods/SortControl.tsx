import { ArrowDown, ArrowUp } from "lucide-react";

import { Button } from "@/components/ui/button";
import { SORT_FIELDS, type InactiveSort, type SortField } from "@/lib/modSort";

type SortControlProps = {
  sort: InactiveSort;
  onChange: (sort: InactiveSort) => void;
};

/** Picks what a list is ordered by and whether it runs ascending or descending. */
export function SortControl({ sort, onChange }: SortControlProps) {
  const ascending = sort.direction === "asc";
  const DirectionIcon = ascending ? ArrowUp : ArrowDown;
  return (
    <div className="flex items-center gap-1">
      <select
        aria-label="Sort by"
        value={sort.field}
        onChange={(e) => onChange({ ...sort, field: e.target.value as SortField })}
        className="h-7 rounded-md border bg-background px-1 text-xs"
      >
        {SORT_FIELDS.map(({ field, label }) => (
          <option key={field} value={field}>
            {label}
          </option>
        ))}
      </select>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={ascending ? "Ascending" : "Descending"}
        title={ascending ? "Ascending" : "Descending"}
        onClick={() => onChange({ ...sort, direction: ascending ? "desc" : "asc" })}
      >
        <DirectionIcon />
      </Button>
    </div>
  );
}
