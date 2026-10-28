import type { Mod, ModsById } from "@/lib/types";

/** Source of mods that Steam installs for a Workshop subscription. */
const WORKSHOP_SOURCE = "workshop";

/** Source of the game's own content: the base game and its expansions. */
const OFFICIAL_SOURCE = "official";

/** Sources whose mods can't be deleted from here; the backend refuses them too. */
const PROTECTED_SOURCES = [OFFICIAL_SOURCE, WORKSHOP_SOURCE];

export function isDeletableSource(source: string): boolean {
  return !PROTECTED_SOURCES.includes(source);
}

export function isDeletable(mod: Mod): boolean {
  return isDeletableSource(mod.source);
}

/** The game's own content, which a cleared list keeps. */
export function isOfficial(mod: Mod): boolean {
  return mod.source === OFFICIAL_SOURCE;
}

/** Official content that isn't the base game (DLC), as flagged by the game adapter. */
export function isExpansion(mod: Mod): boolean {
  const { extra } = mod;
  const flagged =
    typeof extra === "object" && extra !== null && "expansion" in extra && extra.expansion === true;
  return isOfficial(mod) && flagged;
}

/** Workshop mods are removed by unsubscribing from them instead. */
export function isWorkshop(mod: Mod): boolean {
  return mod.source === WORKSHOP_SOURCE;
}

/** The mods in `ids` that are installed, in that order. */
export function modsOf(ids: string[], mods: ModsById): Mod[] {
  return ids.flatMap((id) => (id in mods ? [mods[id]] : []));
}

/** The web page of each mod in `ids` that declares one, one per line. */
export function urlsText(ids: string[], mods: ModsById): string {
  return modsOf(ids, mods)
    .flatMap((mod) => (mod.url ? [mod.url] : []))
    .join("\n");
}
