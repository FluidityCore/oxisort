import type { Mod, ModsById } from "@/lib/types";

/** Source of mods that Steam installs for a Workshop subscription. */
const WORKSHOP_SOURCE = "workshop";

/** Sources whose mods can't be deleted from here; the backend refuses them too. */
const PROTECTED_SOURCES = ["official", WORKSHOP_SOURCE];

export function isDeletable(mod: Mod): boolean {
  return !PROTECTED_SOURCES.includes(mod.source);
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
