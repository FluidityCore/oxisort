import { t } from "i18next";

import type {
  DuplicateRule,
  ExtraRelations,
  IgnoredIssue,
  Issue,
  RuleComments,
  RuleSet,
} from "@/lib/types";

/** Which of a mod's relations a rule edits. */
export type RelationKind = keyof ExtraRelations;

export const RELATION_KINDS: RelationKind[] = ["load_after", "load_before", "incompatible_with"];

/** `IgnoredIssue.kind` that hides every issue of a mod. */
export const ALL_ISSUES = "all";

const KIND_LABELS = {
  [ALL_ISSUES]: "rules.kind.all",
  MissingDependency: "rules.kind.missingDependency",
  Incompatible: "rules.kind.incompatible",
  Duplicate: "rules.kind.duplicate",
  UnsupportedVersion: "rules.kind.unsupportedVersion",
  DependencyVersion: "rules.kind.dependencyVersion",
  OrderViolation: "rules.kind.orderViolation",
} as const;

function isKnownKind(kind: string): kind is keyof typeof KIND_LABELS {
  return Object.hasOwn(KIND_LABELS, kind);
}

/** A game-specific kind goes by its code, named in `rules.kind.game`. */
export function describeIgnoredKind(kind: string): string {
  return isKnownKind(kind)
    ? t(KIND_LABELS[kind])
    : t(`rules.kind.game.${kind}`, { defaultValue: kind });
}

/** The name of an issue's kind, without its details (what the backend ignores by). */
export function issueKindTag(issue: Issue): string {
  const kind = issue.kind;
  if (typeof kind !== "object") return kind;
  return kind.GameSpecific?.code ?? Object.keys(kind)[0];
}

/** What to ignore: just this kind of issue of the mod, or everything about the mod. */
export function ignoreEntry(issue: Issue, scope: "issue" | "mod"): IgnoredIssue {
  return { mod_id: issue.mod_id.id, kind: scope === "mod" ? ALL_ISSUES : issueKindTag(issue) };
}

const NO_RELATIONS: ExtraRelations = { load_after: [], load_before: [], incompatible_with: [] };

/** The user's relations of `id`. */
export function relationsOf(rules: RuleSet, id: string): ExtraRelations {
  return rules.relations[id] ?? NO_RELATIONS;
}

function withRelations(rules: RuleSet, id: string, relations: ExtraRelations): RuleSet {
  const others = Object.entries(rules.relations).filter(([other]) => other !== id);
  const empty = RELATION_KINDS.every((kind) => relations[kind].length === 0);
  const entries = empty ? others : [...others, [id, relations] as const];
  return { ...rules, relations: Object.fromEntries(entries) };
}

export function addRelation(rules: RuleSet, id: string, kind: RelationKind, other: string) {
  const current = relationsOf(rules, id);
  if (current[kind].includes(other)) return rules;
  return withRelations(rules, id, { ...current, [kind]: [...current[kind], other] });
}

export function removeRelation(rules: RuleSet, id: string, kind: RelationKind, other: string) {
  const current = relationsOf(rules, id);
  const kept = current[kind].filter((found) => found !== other);
  return withRelations(rules, id, { ...current, [kind]: kept });
}

/** The tier the user put `id` in, if any. */
export function userTierOf(rules: RuleSet, id: string): string | null {
  const found = Object.entries(rules.tier_members).find(([, members]) => members.includes(id));
  return found ? found[0] : null;
}

/** Puts `id` in `tier` (and out of any other one the user chose), or in none. */
export function setUserTier(rules: RuleSet, id: string, tier: string | null): RuleSet {
  const next: RuleSet["tier_members"] = {};
  for (const [name, members] of Object.entries(rules.tier_members)) {
    const kept = members.filter((member) => member !== id);
    if (kept.length > 0) next[name] = kept;
  }
  if (tier !== null) next[tier] = [...(next[tier] ?? []), id];
  return { ...rules, tier_members: next };
}

/** Kind of the rule that puts a mod in a tier; its value is the tier's name. */
export const TIER_KIND = "tier";

/** Identifies one rule of a mod, like the backend does: `load_after:other.mod`, `tier:load last`. */
export function ruleKey(kind: RelationKind | typeof TIER_KIND, value: string): string {
  return `${kind}:${value}`;
}

export function commentOf(comments: RuleComments, id: string, key: string): string {
  return comments[id]?.[key] ?? "";
}

/** `comments` with the note of one rule replaced; a blank note removes it. */
export function setComment(
  comments: RuleComments,
  id: string,
  key: string,
  text: string,
): RuleComments {
  const { [id]: current = {}, ...others } = comments;
  const rest = Object.fromEntries(Object.entries(current).filter(([found]) => found !== key));
  const notes = text.trim() === "" ? rest : { ...rest, [key]: text.trim() };
  return Object.keys(notes).length === 0 ? others : { ...others, [id]: notes };
}

/** The duplicate warning of one rule, if it has one. */
export function duplicateOf(
  duplicates: DuplicateRule[],
  id: string,
  key: string,
): DuplicateRule | undefined {
  return duplicates.find((found) => found.mod_id === id && found.key === key);
}
