import { ArrowDown, ArrowUp } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { SORT_FIELDS, type InactiveSort, type SortField } from "@/lib/modSort";

type SortControlProps = {
  sort: InactiveSort;
  /** What the game calls a mod's id. */
  idLabel: string;
  onChange: (sort: InactiveSort) => void;
};

/** Picks what a list is ordered by and whether it runs ascending or descending. */
export function SortControl({ sort, idLabel, onChange }: SortControlProps) {
  const { t } = useTranslation();
  const ascending = sort.direction === "asc";
  const direction = t(ascending ? "mods.sort.ascending" : "mods.sort.descending");
  const DirectionIcon = ascending ? ArrowUp : ArrowDown;
  return (
    <div className="flex items-center gap-1">
      <select
        aria-label={t("mods.sort.label")}
        value={sort.field}
        onChange={(e) => onChange({ ...sort, field: e.target.value as SortField })}
        className="h-7 rounded-md border bg-background px-1 text-xs"
      >
        {SORT_FIELDS.map(({ field }) => (
          <option key={field} value={field}>
            {field === "packageId" ? idLabel : t(`mods.sort.${field}`)}
          </option>
        ))}
      </select>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={direction}
        title={direction}
        onClick={() => onChange({ ...sort, direction: ascending ? "desc" : "asc" })}
      >
        <DirectionIcon />
      </Button>
    </div>
  );
}
