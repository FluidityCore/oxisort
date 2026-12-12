import { isDeletable, isWorkshop, modsOf } from "@/lib/modActions";
import type { Mod, ModsById } from "@/lib/types";

/** The delete and convert actions of the mod menu's submenu, in menu order. */
export const MOD_OPTIONS = [
  "deleteKeepDds",
  "deleteAndUnsubscribe",
  "resubscribe",
  "redownload",
  "toLocal",
  "toWorkshop",
  "toSteamCmd",
] as const;

export type ModOption = (typeof MOD_OPTIONS)[number];

/** The published file id the game adapter found for a mod, if it is a valid one. */
export function workshopIdOf(mod: Mod): string | null {
  const extra: unknown = mod.extra;
  if (extra === null || typeof extra !== "object") return null;
  const id = (extra as Record<string, unknown>).workshop_id;
  return typeof id === "string" && /^\d+$/.test(id) ? id : null;
}

/**
 * The other Workshop mods of the items the mods of `ids` come from, in scan order. Steam
 * removes a whole item on unsubscribing, so they leave too.
 */
export function workshopSiblings(ids: string[], mods: ModsById): Mod[] {
  const picked = new Set(ids);
  const itemOfWorkshop = (mod: Mod) => (isWorkshop(mod) ? workshopIdOf(mod) : null);
  const items = new Set(modsOf(ids, mods).map(itemOfWorkshop));
  return Object.values(mods).filter((mod) => {
    const item = itemOfWorkshop(mod);
    return item !== null && items.has(item) && !picked.has(mod.id.id);
  });
}

/** The Workshop items of the mods SteamCMD downloaded, by mod id. */
export type SteamCmdItems = Readonly<Record<string, string>>;

/** The Workshop item of a mod: where SteamCMD got it, or the id its folder declares. */
export function itemOf(mod: Mod, steamcmd: SteamCmdItems): string | null {
  return steamcmd[mod.id.id] ?? workshopIdOf(mod);
}

/** What the game offers that the options depend on. */
export type OptionsSupport = {
  /** Whether the game is on Steam, so the Steam and SteamCMD options apply. */
  steam: boolean;
  /** Whether the game's textures can be optimized, so mods have `.dds` textures worth keeping. */
  textures: boolean;
};

/**
 * The ids of the `mods` each option applies to. Delete keeping textures takes
 * local and SteamCMD mods of a game with `textures`; the Steam options take
 * Workshop mods; re-downloading takes SteamCMD mods; converting takes any of
 * them but only local mods with a Workshop id can go to the Workshop or
 * SteamCMD. Without `steam`, only deleting keeping textures is left; official
 * mods are in none.
 */
export function optionIds(
  mods: Mod[],
  steamcmd: SteamCmdItems,
  { steam, textures }: OptionsSupport,
): Record<ModOption, string[]> {
  const ids = (keep: (mod: Mod) => boolean) => mods.filter(keep).map((mod) => mod.id.id);
  const isSteamCmd = (mod: Mod) => isDeletable(mod) && mod.id.id in steamcmd;
  const isLocal = (mod: Mod) => isDeletable(mod) && !isSteamCmd(mod);
  const workshop = (mod: Mod) => steam && isWorkshop(mod);
  const movable = (mod: Mod) => steam && isLocal(mod) && workshopIdOf(mod) !== null;
  return {
    deleteKeepDds: textures ? ids(isDeletable) : [],
    deleteAndUnsubscribe: ids(workshop),
    resubscribe: ids(workshop),
    redownload: ids((mod) => steam && isSteamCmd(mod)),
    toLocal: ids((mod) => workshop(mod) || (steam && isSteamCmd(mod))),
    toWorkshop: ids(movable),
    toSteamCmd: ids(movable),
  };
}

/**
 * The key of the text that asks before `option`. Resubscribing and re-downloading clear
 * out the mods' folders first, and keep their `.dds` textures only in a game whose
 * textures can be optimized (`textures`), so only there do they say so.
 */
export function descriptionKey(option: ModOption, textures: boolean) {
  return textures && (option === "resubscribe" || option === "redownload")
    ? (`mods.options.${option}.descriptionKeepDds` as const)
    : (`mods.options.${option}.description` as const);
}
