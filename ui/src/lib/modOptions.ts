import { isDeletable, isWorkshop } from "@/lib/modActions";
import type { Mod } from "@/lib/types";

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

/** The Workshop items of the mods SteamCMD downloaded, by mod id. */
export type SteamCmdItems = Readonly<Record<string, string>>;

/** The Workshop item of a mod: where SteamCMD got it, or the id its folder declares. */
export function itemOf(mod: Mod, steamcmd: SteamCmdItems): string | null {
  return steamcmd[mod.id.id] ?? workshopIdOf(mod);
}

/**
 * The ids of the `mods` each option applies to. Delete keeping textures takes
 * local and SteamCMD mods; the Steam options take Workshop mods; re-downloading
 * takes SteamCMD mods; converting takes any of them but only local mods with a
 * Workshop id can go to the Workshop or SteamCMD. `steam` is whether the game is
 * on Steam; official mods are in none.
 */
export function optionIds(
  mods: Mod[],
  steamcmd: SteamCmdItems,
  steam: boolean,
): Record<ModOption, string[]> {
  const ids = (keep: (mod: Mod) => boolean) => mods.filter(keep).map((mod) => mod.id.id);
  const isSteamCmd = (mod: Mod) => isDeletable(mod) && mod.id.id in steamcmd;
  const isLocal = (mod: Mod) => isDeletable(mod) && !isSteamCmd(mod);
  const workshop = (mod: Mod) => steam && isWorkshop(mod);
  const movable = (mod: Mod) => steam && isLocal(mod) && workshopIdOf(mod) !== null;
  return {
    deleteKeepDds: ids(isDeletable),
    deleteAndUnsubscribe: ids(workshop),
    resubscribe: ids(workshop),
    redownload: ids((mod) => steam && isSteamCmd(mod)),
    toLocal: ids((mod) => workshop(mod) || (steam && isSteamCmd(mod))),
    toWorkshop: ids(movable),
    toSteamCmd: ids(movable),
  };
}
