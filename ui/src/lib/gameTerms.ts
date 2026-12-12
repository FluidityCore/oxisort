import i18n, { t } from "i18next";

import type { GameTerms } from "@/bindings";

/** The file name of the game's manifest, without the folders it sits in inside a mod. */
export function manifestName(terms: GameTerms): string {
  return terms.manifest.slice(terms.manifest.lastIndexOf("/") + 1);
}

/**
 * What the sort and search menus call the game's mod id: the name the dictionary gives
 * the game's id field, if it has one, else a plain "mod id".
 */
export function modIdLabel(terms: GameTerms, menu: "sort" | "search"): string {
  const own = `mods.modId.byField.${terms.id_field}.${menu}`;
  return i18n.exists(own) ? t(own, { defaultValue: "" }) : t(`mods.modId.${menu}`);
}
