import { TriangleAlert, X } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { ModPicker } from "@/components/rules/ModPicker";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  RELATION_KINDS,
  TIER_KIND,
  addRelation,
  commentOf,
  duplicateOf,
  relationsOf,
  removeRelation,
  ruleKey,
  setUserTier,
  userTierOf,
} from "@/lib/userRules";
import type {
  CommunityRulesForMod,
  DuplicateRule,
  ExtraRelations,
  ModsById,
  RuleComments,
  RuleSet,
} from "@/lib/types";

/** Which read-only rules are shown next to the user's. */
export type RuleSources = { about: boolean; community: boolean };

type ModRulesEditorProps = {
  modId: string;
  /** The file where the mod declares its own rules, as the game names it. */
  manifest: string;
  mods: ModsById;
  rules: RuleSet;
  comments: RuleComments;
  duplicates: DuplicateRule[];
  tiers: string[];
  /** The tiers that force the mod to load early or late, if the game has them. */
  topTier: string | null;
  bottomTier: string | null;
  /** What the community rules say about this mod. */
  community: CommunityRulesForMod | null;
  /** What the mod itself declares in its manifest. */
  about: ExtraRelations;
  show: RuleSources;
  onChange: (rules: RuleSet) => void;
  onComment: (key: string, text: string) => void;
};

/** The user's relations and tier for one mod, next to the mod's and the community's. */
export function ModRulesEditor(props: ModRulesEditorProps) {
  const { modId, mods, rules, comments, duplicates, community, about, show } = props;
  const { t } = useTranslation();
  const own = relationsOf(rules, modId);
  const nameOf = (id: string) => mods[id]?.name ?? id;
  const others = (kind: (typeof RELATION_KINDS)[number]) => [
    ...(show.about ? about[kind].map((id) => ({ id, from: "about" as const })) : []),
    ...(show.community
      ? (community?.[kind] ?? []).map((id) => ({ id, from: "community" as const }))
      : []),
  ];
  return (
    <div className="flex flex-col gap-4">
      {RELATION_KINDS.map((kind) => (
        <RelationSection
          key={kind}
          label={t(`rules.relation.${kind}`)}
          manifest={props.manifest}
          own={own[kind]}
          fromOthers={others(kind).filter((found) => !own[kind].includes(found.id))}
          exclude={[modId, ...own[kind]]}
          mods={mods}
          nameOf={nameOf}
          noteOf={(id) => ({
            text: commentOf(comments, modId, ruleKey(kind, id)),
            duplicate: duplicateOf(duplicates, modId, ruleKey(kind, id)),
            onSave: (text) => props.onComment(ruleKey(kind, id), text),
          })}
          onAdd={(other) => props.onChange(addRelation(rules, modId, kind, other))}
          onRemove={(other) => props.onChange(removeRelation(rules, modId, kind, other))}
        />
      ))}
      <TierSection
        {...props}
        chosen={userTierOf(rules, modId)}
        fromCommunity={show.community ? (community?.tiers ?? []) : []}
      />
    </div>
  );
}

type Note = {
  text: string;
  duplicate: DuplicateRule | undefined;
  onSave: (text: string) => void;
};

type RelationSectionProps = {
  label: string;
  /** Names the rules the mod declares itself. */
  manifest: string;
  own: string[];
  fromOthers: { id: string; from: "about" | "community" }[];
  exclude: string[];
  mods: ModsById;
  nameOf: (id: string) => string;
  noteOf: (id: string) => Note;
  onAdd: (id: string) => void;
  onRemove: (id: string) => void;
};

function RelationSection(props: RelationSectionProps) {
  const { t } = useTranslation();
  const { label, manifest, own, fromOthers, exclude, mods, nameOf, noteOf, onAdd, onRemove } =
    props;
  return (
    <section aria-label={label} className="flex flex-col gap-2">
      <h3 className="text-xs font-medium">{label}</h3>
      <ul className="flex flex-col gap-1">
        {own.map((id) => (
          <OwnRule
            key={id}
            name={nameOf(id)}
            note={noteOf(id)}
            removeLabel={t("rules.editor.removeFrom", { name: nameOf(id), label })}
            onRemove={() => onRemove(id)}
          />
        ))}
      </ul>
      <ul className="flex flex-wrap gap-1">
        {fromOthers.map(({ id, from }) => (
          <li
            key={`${from}/${id}`}
            className="flex items-center gap-1 rounded-md border py-0.5 pr-1 pl-2 text-sm"
          >
            {nameOf(id)}
            <Badge variant="outline">
              {from === "about" ? manifest : t("rules.editor.community")}
            </Badge>
          </li>
        ))}
      </ul>
      <ModPicker
        mods={mods}
        exclude={exclude}
        label={t("rules.editor.addTo", { label })}
        onPick={onAdd}
      />
    </section>
  );
}

type OwnRuleProps = { name: string; note: Note; removeLabel: string; onRemove: () => void };

/** One of the user's rules: what it says, its comment and a way to remove it. */
function OwnRule({ name, note, removeLabel, onRemove }: OwnRuleProps) {
  const { t } = useTranslation();
  return (
    <li className="flex flex-col gap-1 rounded-md border p-2" data-testid="own-rule">
      <div className="flex items-center gap-2">
        <span className="min-w-0 flex-1 truncate text-sm">{name}</span>
        <Badge variant="secondary">{t("rules.editor.you")}</Badge>
        <DuplicateWarning duplicate={note.duplicate} />
        <Button variant="ghost" size="icon-xs" aria-label={removeLabel} onClick={onRemove}>
          <X />
        </Button>
      </div>
      <RuleComment name={name} text={note.text} onSave={note.onSave} />
    </li>
  );
}

function DuplicateWarning({ duplicate }: { duplicate: DuplicateRule | undefined }) {
  const { t } = useTranslation();
  if (!duplicate) return null;
  return (
    <Badge variant="outline" className="gap-1 text-warning" role="status">
      <TriangleAlert className="size-3" />
      {t(`rules.editor.duplicate.${duplicate.source}`)}
    </Badge>
  );
}

type RuleCommentProps = { name: string; text: string; onSave: (text: string) => void };

/** A note about one rule, saved when the field loses focus. */
function RuleComment({ name, text, onSave }: RuleCommentProps) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(text);
  const [seen, setSeen] = useState(text);
  if (text !== seen) {
    // The saved note changed from outside (e.g. an import): show it.
    setSeen(text);
    setDraft(text);
  }
  const save = () => {
    if (draft.trim() !== text) onSave(draft);
  };
  return (
    <Input
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={save}
      onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
      placeholder={t("rules.editor.commentPlaceholder")}
      aria-label={t("rules.editor.commentOn", { name })}
      className="h-7 text-xs"
    />
  );
}

type TierSectionProps = {
  modId: string;
  tiers: string[];
  topTier: string | null;
  bottomTier: string | null;
  chosen: string | null;
  fromCommunity: string[];
  comments: RuleComments;
  duplicates: DuplicateRule[];
  onChange: (rules: RuleSet) => void;
  onComment: (key: string, text: string) => void;
  rules: RuleSet;
};

function TierSection(props: TierSectionProps) {
  const { t } = useTranslation();
  const { modId, tiers, chosen, fromCommunity, rules, onChange } = props;
  const choose = (tier: string | null) => onChange(setUserTier(rules, modId, tier));
  const toggle = (tier: string) => choose(chosen === tier ? null : tier);
  return (
    <section aria-label={t("rules.editor.tier")} className="flex flex-col gap-2">
      <h3 className="text-xs font-medium">{t("rules.editor.tier")}</h3>
      <div className="flex flex-wrap items-center gap-1">
        <ForceButton tier={props.topTier} chosen={chosen} label="forceTop" onToggle={toggle} />
        <ForceButton
          tier={props.bottomTier}
          chosen={chosen}
          label="forceBottom"
          onToggle={toggle}
        />
      </div>
      <div className="flex flex-wrap items-center gap-1">
        {tiers.map((tier) => (
          <Button
            key={tier}
            variant={chosen === tier ? "default" : "outline"}
            size="sm"
            aria-pressed={chosen === tier}
            onClick={() => toggle(tier)}
          >
            {tier}
          </Button>
        ))}
      </div>
      {chosen !== null && <TierNote {...props} tier={chosen} />}
      {fromCommunity.length > 0 && (
        <p className="text-xs text-muted-foreground">
          {t(
            chosen !== null ? "rules.editor.communityTiersReplaced" : "rules.editor.communityTiers",
            { tiers: fromCommunity.join(", ") },
          )}
        </p>
      )}
    </section>
  );
}

type ForceButtonProps = {
  tier: string | null;
  chosen: string | null;
  label: "forceTop" | "forceBottom";
  onToggle: (tier: string) => void;
};

/** Puts the mod in the tier that makes it load as early or as late as the game allows. */
function ForceButton({ tier, chosen, label, onToggle }: ForceButtonProps) {
  const { t } = useTranslation();
  if (tier === null) return null;
  return (
    <Button
      variant={chosen === tier ? "default" : "outline"}
      size="sm"
      aria-pressed={chosen === tier}
      onClick={() => onToggle(tier)}
    >
      {t(`rules.editor.${label}`)}
    </Button>
  );
}

function TierNote(props: TierSectionProps & { tier: string }) {
  const { t } = useTranslation();
  const { modId, tier, comments, duplicates, onComment } = props;
  const key = ruleKey(TIER_KIND, tier);
  return (
    <div className="flex flex-col gap-1 rounded-md border p-2">
      <div className="flex items-center gap-2">
        <span className="min-w-0 flex-1 truncate text-sm">{tier}</span>
        <Badge variant="secondary">{t("rules.editor.you")}</Badge>
        <DuplicateWarning duplicate={duplicateOf(duplicates, modId, key)} />
      </div>
      <RuleComment
        name={tier}
        text={commentOf(comments, modId, key)}
        onSave={(text) => onComment(key, text)}
      />
    </div>
  );
}
