import { X } from "lucide-react";

import { ModPicker } from "@/components/rules/ModPicker";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  RELATION_KINDS,
  addRelation,
  relationsOf,
  removeRelation,
  setUserTier,
  userTierOf,
} from "@/lib/userRules";
import type { CommunityRulesForMod, ModsById, RuleSet } from "@/lib/types";

type ModRulesEditorProps = {
  modId: string;
  mods: ModsById;
  rules: RuleSet;
  tiers: string[];
  /** What the community rules say about this mod. */
  community: CommunityRulesForMod | null;
  onChange: (rules: RuleSet) => void;
};

/** The user's relations and tier for one mod, next to the community's. */
export function ModRulesEditor({
  modId,
  mods,
  rules,
  tiers,
  community,
  onChange,
}: ModRulesEditorProps) {
  const own = relationsOf(rules, modId);
  const nameOf = (id: string) => mods[id]?.name ?? id;
  return (
    <div className="flex flex-col gap-4">
      {RELATION_KINDS.map(({ kind, label }) => (
        <RelationSection
          key={kind}
          label={label}
          own={own[kind]}
          fromCommunity={(community?.[kind] ?? []).filter((id) => !own[kind].includes(id))}
          exclude={[modId, ...own[kind]]}
          mods={mods}
          nameOf={nameOf}
          onAdd={(other) => onChange(addRelation(rules, modId, kind, other))}
          onRemove={(other) => onChange(removeRelation(rules, modId, kind, other))}
        />
      ))}
      <TierSection
        tiers={tiers}
        chosen={userTierOf(rules, modId)}
        fromCommunity={community?.tiers ?? []}
        onChoose={(tier) => onChange(setUserTier(rules, modId, tier))}
      />
    </div>
  );
}

type RelationSectionProps = {
  label: string;
  own: string[];
  fromCommunity: string[];
  exclude: string[];
  mods: ModsById;
  nameOf: (id: string) => string;
  onAdd: (id: string) => void;
  onRemove: (id: string) => void;
};

function RelationSection(props: RelationSectionProps) {
  const { label, own, fromCommunity, exclude, mods, nameOf, onAdd, onRemove } = props;
  return (
    <section aria-label={label} className="flex flex-col gap-2">
      <h3 className="text-xs font-medium">{label}</h3>
      <ul className="flex flex-wrap gap-1">
        {own.map((id) => (
          <li key={id} className="flex items-center gap-1 rounded-md border py-0.5 pl-2 text-sm">
            {nameOf(id)}
            <Badge variant="secondary">You</Badge>
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={`Remove ${nameOf(id)} from ${label}`}
              onClick={() => onRemove(id)}
            >
              <X />
            </Button>
          </li>
        ))}
        {fromCommunity.map((id) => (
          <li
            key={id}
            className="flex items-center gap-1 rounded-md border py-0.5 pr-1 pl-2 text-sm"
          >
            {nameOf(id)}
            <Badge variant="outline">Community</Badge>
          </li>
        ))}
      </ul>
      <ModPicker mods={mods} exclude={exclude} label={`Add to ${label}`} onPick={onAdd} />
    </section>
  );
}

type TierSectionProps = {
  tiers: string[];
  chosen: string | null;
  fromCommunity: string[];
  onChoose: (tier: string | null) => void;
};

function TierSection({ tiers, chosen, fromCommunity, onChoose }: TierSectionProps) {
  return (
    <section aria-label="Tier" className="flex flex-col gap-2">
      <h3 className="text-xs font-medium">Tier</h3>
      <div className="flex flex-wrap items-center gap-1">
        {tiers.map((tier) => (
          <Button
            key={tier}
            variant={chosen === tier ? "default" : "outline"}
            size="sm"
            aria-pressed={chosen === tier}
            onClick={() => onChoose(chosen === tier ? null : tier)}
          >
            {tier}
          </Button>
        ))}
      </div>
      {fromCommunity.length > 0 && (
        <p className="text-xs text-muted-foreground">
          Community: {fromCommunity.join(", ")}
          {chosen !== null && " (replaced by your choice)"}
        </p>
      )}
    </section>
  );
}
