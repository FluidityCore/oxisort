import { useTranslation } from "react-i18next";

import { Input } from "@/components/ui/input";
import { SEARCH_ATTRIBUTE } from "@/lib/listFocus";
import { SEARCH_FIELDS, type ModFilter, type SearchField } from "@/lib/modFilter";

type SearchBoxProps = {
  filter: ModFilter;
  /** What the game calls a mod's id. */
  idLabel: string;
  onChange: (filter: ModFilter) => void;
  className?: string;
};

/** The search text and the field it looks in (every field by default). */
export function SearchBox({ filter, idLabel, onChange, className }: SearchBoxProps) {
  const { t } = useTranslation();
  return (
    <div className={`flex items-center gap-1 ${className ?? ""}`}>
      <select
        aria-label={t("mods.search.field")}
        value={filter.field}
        onChange={(e) => onChange({ ...filter, field: e.target.value as SearchField })}
        className="h-7 rounded-md border bg-background px-1 text-xs"
      >
        {SEARCH_FIELDS.map((field) => (
          <option key={field} value={field}>
            {field === "packageId" ? idLabel : t(`mods.search.fields.${field}`)}
          </option>
        ))}
      </select>
      <Input
        value={filter.query}
        onChange={(e) => onChange({ ...filter, query: e.target.value })}
        placeholder={t("mods.listPanel.search")}
        {...{ [SEARCH_ATTRIBUTE]: "" }}
        className="h-7 w-40 max-w-full"
      />
    </div>
  );
}
