import { t } from "i18next";

import type { TranslationPair } from "@/bindings";

/** Names of the installed translations of each target mod, by target id. */
export type TranslationNames = Record<string, string[]>;

export function catalogNeeded(): string {
  return t("workshop.catalog.needed");
}

/** The translations of each target, as the names `nameOf` gives them. */
export function translationNames(
  pairs: TranslationPair[],
  nameOf: (id: string) => string,
): TranslationNames {
  const names: TranslationNames = {};
  for (const { translation_mod_id, target_mod_id } of pairs) {
    (names[target_mod_id] ??= []).push(nameOf(translation_mod_id));
  }
  return names;
}

/**
 * The pairs to add to `active`: the target is active, the translation is
 * installed but not active. A translation of several targets goes after the first.
 */
export function pairsToAdd(
  active: string[],
  installed: (id: string) => boolean,
  pairs: TranslationPair[],
): TranslationPair[] {
  const current = new Set(active);
  const taken = new Set<string>();
  return pairs.filter(({ translation_mod_id, target_mod_id }) => {
    const add =
      current.has(target_mod_id) &&
      !current.has(translation_mod_id) &&
      !taken.has(translation_mod_id) &&
      installed(translation_mod_id);
    if (add) taken.add(translation_mod_id);
    return add;
  });
}

/** `active` with each pair's translation right after its target (and after earlier translations of it). */
export function insertTranslations(active: string[], pairs: TranslationPair[]): string[] {
  const result = [...active];
  const last = new Map<string, string>();
  for (const { translation_mod_id, target_mod_id } of pairs) {
    const after = last.get(target_mod_id) ?? target_mod_id;
    result.splice(result.indexOf(after) + 1, 0, translation_mod_id);
    last.set(target_mod_id, translation_mod_id);
  }
  return result;
}
