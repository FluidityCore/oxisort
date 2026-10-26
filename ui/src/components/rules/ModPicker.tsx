import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { ModsById } from "@/lib/types";

const MAX_RESULTS = 8;

type ModPickerProps = {
  mods: ModsById;
  /** Ids that can't be picked (e.g. the mod itself, or ones already added). */
  exclude: string[];
  /** Accessible name of the search box. */
  label: string;
  onPick: (id: string) => void;
};

/** Search box over the installed mods by name or id; picking one clears it. */
export function ModPicker({ mods, exclude, label, onPick }: ModPickerProps) {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");
  const matches = useMemo(() => {
    const needle = query.trim().toLowerCase();
    if (needle === "") return [];
    return Object.values(mods)
      .filter((found) => !exclude.includes(found.id.id))
      .filter((found) => `${found.name} ${found.id.id}`.toLowerCase().includes(needle))
      .sort((a, b) => a.name.localeCompare(b.name))
      .slice(0, MAX_RESULTS);
  }, [mods, exclude, query]);

  const pick = (id: string) => {
    setQuery("");
    onPick(id);
  };

  return (
    <div className="flex flex-col gap-1">
      <Input
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        placeholder={t("rules.picker.placeholder")}
        aria-label={label}
      />
      {matches.length > 0 && (
        <ul className="rounded-md border" aria-label={t("rules.picker.results", { label })}>
          {matches.map((found) => (
            <li key={found.id.id}>
              <Button
                variant="ghost"
                size="sm"
                className="w-full justify-start"
                onClick={() => pick(found.id.id)}
              >
                {found.name}
                <span className="text-xs font-normal text-muted-foreground">{found.id.id}</span>
              </Button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
