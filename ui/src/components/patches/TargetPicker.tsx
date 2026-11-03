import { Plus, X } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { ModsById } from "@/lib/types";

type TargetPickerProps = {
  mods: ModsById;
  targets: string[];
  onChange: (targets: string[]) => void;
};

const SUGGESTIONS = 8;

/** The mods a patch changes: chosen by name or id among the installed mods. */
export function TargetPicker({ mods, targets, onChange }: TargetPickerProps) {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");
  const suggestions = useMemo(() => suggest(mods, targets, query), [mods, targets, query]);
  const add = (id: string) => {
    onChange([...targets, id]);
    setQuery("");
  };
  return (
    <section className="flex flex-col gap-2" aria-labelledby="patch-targets">
      <h3 id="patch-targets" className="text-base font-semibold">
        {t("patches.targets")}
      </h3>
      <p className="max-w-[65ch] text-sm text-muted-foreground">{t("patches.targetsHelp")}</p>
      <ul className="flex flex-wrap gap-1.5" data-testid="patch-targets">
        {targets.map((id) => (
          <li key={id} className="flex items-center gap-1 rounded-md border px-2 py-0.5 text-sm">
            {mods[id]?.name ?? id}
            <button
              type="button"
              aria-label={t("patches.removeTarget", { name: mods[id]?.name ?? id })}
              onClick={() => onChange(targets.filter((target) => target !== id))}
              className="rounded text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
            >
              <X className="size-3.5" />
            </button>
          </li>
        ))}
      </ul>
      <Input
        value={query}
        placeholder={t("patches.targetSearch")}
        aria-label={t("patches.targetSearch")}
        onChange={(event) => setQuery(event.target.value)}
        className="max-w-md"
      />
      {suggestions.length > 0 && (
        <ul className="flex max-w-md flex-col gap-0.5">
          {suggestions.map(([id, name]) => (
            <li key={id}>
              <Button
                variant="ghost"
                size="sm"
                className="w-full justify-start"
                onClick={() => add(id)}
              >
                <Plus /> <span className="truncate">{name}</span>
                <span className="truncate text-xs text-muted-foreground">{id}</span>
              </Button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** Installed mods matching the query by name or id, not chosen yet. */
function suggest(mods: ModsById, targets: string[], query: string): [string, string][] {
  const needle = query.trim().toLowerCase();
  if (!needle) return [];
  return Object.entries(mods)
    .filter(([id]) => !targets.includes(id))
    .filter(
      ([id, mod]) => id.toLowerCase().includes(needle) || mod.name.toLowerCase().includes(needle),
    )
    .slice(0, SUGGESTIONS)
    .map(([id, mod]) => [id, mod.name]);
}
