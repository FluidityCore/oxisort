import { Plus, Wrench } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import type { PatchInfo_Serialize as PatchInfo } from "@/bindings";
import { PatchEditor } from "@/components/patches/PatchEditor";
import { PatchStateBadge } from "@/components/patches/PatchStateBadge";
import { Button } from "@/components/ui/button";
import type { Patches } from "@/hooks/usePatches";
import type { ModsById } from "@/lib/types";
import { cn } from "@/lib/utils";

type PatchesViewProps = { patches: Patches; mods: ModsById };

/** "new" edits a patch not saved yet; null shows the explanation. */
type Selection = string | "new" | null;

/** The Patches tab: the instance's patches over other mods, and the editor of the chosen one. */
export function PatchesView({ patches, mods }: PatchesViewProps) {
  const { t } = useTranslation();
  const [selected, setSelected] = useState<Selection>(null);
  const overview = patches.overview;
  if (overview && !overview.supported) {
    return <p className="p-6 text-sm text-muted-foreground">{t("patches.notSupported")}</p>;
  }
  const current = overview?.patches.find((patch) => patch.id === selected) ?? null;
  return (
    <main className="flex min-h-0 flex-1" data-testid="patches-view">
      <PatchList
        patches={overview?.patches ?? []}
        selected={selected}
        folder={overview?.folder ?? null}
        onSelect={setSelected}
      />
      <section className="flex min-h-0 flex-1 flex-col overflow-y-auto px-6 py-5">
        {selected === null ? (
          <PatchIntro onNew={() => setSelected("new")} />
        ) : (
          <PatchEditor
            key={selected}
            patch={current}
            patches={patches}
            mods={mods}
            onSaved={setSelected}
            onDeleted={() => setSelected(null)}
          />
        )}
      </section>
    </main>
  );
}

type PatchListProps = {
  patches: PatchInfo[];
  selected: Selection;
  folder: string | null;
  onSelect: (selection: Selection) => void;
};

function PatchList({ patches, selected, folder, onSelect }: PatchListProps) {
  const { t } = useTranslation();
  return (
    <aside className="flex w-72 shrink-0 flex-col gap-3 border-r bg-muted/30 p-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-base font-semibold">{t("patches.title")}</h2>
        <Button size="sm" variant="outline" onClick={() => onSelect("new")}>
          <Plus /> {t("patches.new")}
        </Button>
      </div>
      <ul
        className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto"
        aria-label={t("patches.title")}
      >
        {patches.map((patch) => (
          <li key={patch.id}>
            <PatchListItem patch={patch} active={patch.id === selected} onSelect={onSelect} />
          </li>
        ))}
        {patches.length === 0 && (
          <li className="px-2 py-1 text-sm text-muted-foreground">{t("patches.none")}</li>
        )}
      </ul>
      {folder && (
        <p className="truncate text-xs text-muted-foreground" title={folder}>
          {t("patches.folder", { folder })}
        </p>
      )}
    </aside>
  );
}

type PatchListItemProps = { patch: PatchInfo; active: boolean; onSelect: (id: string) => void };

function PatchListItem({ patch, active, onSelect }: PatchListItemProps) {
  return (
    <button
      type="button"
      aria-current={active ? "true" : undefined}
      onClick={() => onSelect(patch.id)}
      className={cn(
        "flex w-full flex-col items-start gap-1 rounded-md px-2 py-1.5 text-left text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring",
        active && "bg-muted",
      )}
    >
      <span className="flex w-full items-center justify-between gap-2">
        <span className="truncate font-medium">{patch.title}</span>
        <PatchStateBadge state={patch.state} />
      </span>
      <span className="w-full truncate text-xs text-muted-foreground">
        {patch.targets.map((target) => target.name).join(", ")}
      </span>
    </button>
  );
}

function PatchIntro({ onNew }: { onNew: () => void }) {
  const { t } = useTranslation();
  return (
    <div className="flex max-w-[60ch] flex-col items-start gap-3">
      <Wrench className="size-6 text-muted-foreground" aria-hidden="true" />
      <h2 className="text-xl font-semibold">{t("patches.introTitle")}</h2>
      <p className="text-sm text-muted-foreground">{t("patches.intro")}</p>
      <p className="text-sm text-muted-foreground">{t("patches.introUpdates")}</p>
      <Button onClick={onNew}>
        <Plus /> {t("patches.new")}
      </Button>
    </div>
  );
}
