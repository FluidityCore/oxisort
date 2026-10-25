import type { Mod, ModsById } from "@/lib/types";

/** Sources whose mods can't be deleted from here; the backend refuses them too. */
const PROTECTED_SOURCES = ["official", "workshop"];

export function isDeletable(mod: Mod): boolean {
  return !PROTECTED_SOURCES.includes(mod.source);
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
