import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import type { DefEntry } from "@/bindings";
import { DefTree, type ChosenNode } from "@/components/patches/DefTree";
import { OperationBuilder } from "@/components/patches/OperationBuilder";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { Patches } from "@/hooks/usePatches";
import type { ModsById } from "@/lib/types";

type PatchAssistantProps = {
  patches: Patches;
  mods: ModsById;
  targets: string[];
  onAdd: (operation: string) => void;
};

const SHOWN = 200;

/**
 * Builds an operation without writing XPath: pick a target mod and one of its definitions, click
 * the node to change in its XML, choose what to do and append the operation to the patch.
 */
export function PatchAssistant({ patches, mods, targets, onAdd }: PatchAssistantProps) {
  const { t } = useTranslation();
  const [modId, setModId] = useState<string | null>(null);
  const [def, setDef] = useState<DefEntry | null>(null);
  const [node, setNode] = useState<ChosenNode | null>(null);
  const target = modId && targets.includes(modId) ? modId : (targets[0] ?? null);
  const chooseDef = (next: DefEntry | null) => {
    setDef(next);
    setNode(null);
  };
  return (
    <section className="flex flex-col gap-3 border-t pt-5" aria-labelledby="patch-assistant">
      <h3 id="patch-assistant" className="text-base font-semibold">
        {t("patches.assistant")}
      </h3>
      <p className="max-w-[65ch] text-sm text-muted-foreground">{t("patches.assistantHelp")}</p>
      {target === null ? (
        <p className="text-sm text-muted-foreground">{t("patches.assistantNeedsTarget")}</p>
      ) : (
        <>
          <ModChoice
            mods={mods}
            targets={targets}
            value={target}
            onChange={(id) => {
              setModId(id);
              chooseDef(null);
            }}
          />
          <DefChoice
            key={target}
            patches={patches}
            modId={target}
            chosen={def}
            onChoose={chooseDef}
          />
          {def && (
            <DefTree
              key={`${target}:${def.kind}:${def.name}`}
              patches={patches}
              modId={target}
              def={def}
              chosen={node}
              onChoose={setNode}
            />
          )}
          {node && <OperationBuilder key={node.path} node={node} onAdd={onAdd} />}
        </>
      )}
    </section>
  );
}

type ModChoiceProps = {
  mods: ModsById;
  targets: string[];
  value: string;
  onChange: (id: string) => void;
};

function ModChoice({ mods, targets, value, onChange }: ModChoiceProps) {
  const { t } = useTranslation();
  return (
    <Select value={value} onValueChange={onChange}>
      <SelectTrigger aria-label={t("patches.chooseMod")} className="w-full max-w-md">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        {targets.map((id) => (
          <SelectItem key={id} value={id}>
            {mods[id]?.name ?? id}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

type DefChoiceProps = {
  patches: Patches;
  modId: string;
  chosen: DefEntry | null;
  onChoose: (def: DefEntry) => void;
};

function DefChoice({ patches, modId, chosen, onChoose }: DefChoiceProps) {
  const { t } = useTranslation();
  const [defs, setDefs] = useState<DefEntry[] | null>(null);
  const [query, setQuery] = useState("");
  useEffect(() => {
    void patches.defs(modId).then(setDefs);
    // Definitions depend on the mod only; `patches` changes on every refresh.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modId]);
  const shown = useMemo(() => filterDefs(defs ?? [], query), [defs, query]);
  if (defs === null) return <p className="text-sm text-muted-foreground">{t("patches.loading")}</p>;
  if (defs.length === 0)
    return <p className="text-sm text-muted-foreground">{t("patches.noDefs")}</p>;
  return (
    <div className="flex flex-col gap-2">
      <Input
        value={query}
        placeholder={t("patches.searchDefs", { count: defs.length })}
        aria-label={t("patches.searchDefs", { count: defs.length })}
        onChange={(event) => setQuery(event.target.value)}
        className="max-w-md"
      />
      <ul
        className="flex max-h-48 flex-col overflow-y-auto rounded-md border"
        data-testid="patch-defs"
      >
        {shown.map((def) => (
          <li key={`${def.kind}:${def.name}:${def.file}`}>
            <button
              type="button"
              aria-current={def === chosen ? "true" : undefined}
              onClick={() => onChoose(def)}
              className="flex w-full items-baseline gap-2 px-2 py-1 text-left text-sm outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring aria-[current]:bg-muted"
            >
              <span className="font-medium">{def.name}</span>
              <span className="text-xs text-muted-foreground">{def.kind}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Definitions whose name or kind contains the query, capped so huge mods stay responsive. */
function filterDefs(defs: DefEntry[], query: string): DefEntry[] {
  const needle = query.trim().toLowerCase();
  const found = needle
    ? defs.filter(
        (def) => def.name.toLowerCase().includes(needle) || def.kind.toLowerCase().includes(needle),
      )
    : defs;
  return found.slice(0, SHOWN);
}
