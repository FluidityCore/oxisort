import type { StatsById } from "@/lib/modSort";
import type { FolderStats, ModUpdate } from "@/lib/types";

/** How far back "recently updated" reaches until the user changes it. */
export const RECENT_DAYS = 7;

const SECONDS_PER_DAY = 24 * 60 * 60;

/** What the row's indicator needs: how long "recent" is and, for Workshop mods, how to open the changelog. */
export type RecentMark = { days: number; onOpen?: () => void };

/**
 * When the mod last changed, in seconds: the Workshop's update time when it is
 * known, otherwise its newest file. `null` while neither is known.
 */
export function updatedAt(stats: FolderStats | undefined): number | null {
  return stats?.remote_updated ?? stats?.modified ?? null;
}

/** Whether the mod changed in the last `days` days. `now` is in seconds. */
export function isRecentlyUpdated(
  stats: FolderStats | undefined,
  days: number,
  now = Date.now() / 1000,
): boolean {
  const time = updatedAt(stats);
  return time !== null && time >= now - days * SECONDS_PER_DAY;
}

/** The ids among `ids` that changed in the last `days` days. */
export function recentIds(
  ids: string[],
  stats: StatsById | null,
  days: number,
  now = Date.now() / 1000,
): Set<string> {
  return new Set(ids.filter((id) => isRecentlyUpdated(stats?.[id], days, now)));
}

/**
 * The row's indicator for a mod, if it changed recently. Only a mod with a
 * Workshop update time has a changelog to open.
 */
export function recentMark(
  stats: FolderStats | undefined,
  days: number,
  open: () => void,
): RecentMark | undefined {
  if (!isRecentlyUpdated(stats, days)) return undefined;
  return { days, onOpen: stats?.remote_updated != null ? open : undefined };
}

/**
 * `stats` with the Workshop times a mod update check found. A time newer than
 * the installed copy's wins, since the mod was updated on the Workshop since.
 */
export function withWorkshopTimes(stats: StatsById | null, updates: ModUpdate[]): StatsById | null {
  if (!stats || updates.length === 0) return stats;
  const merged = { ...stats };
  for (const update of updates) {
    const found = merged[update.mod_id];
    if (found) merged[update.mod_id] = { ...found, remote_updated: update.remote_updated };
  }
  return merged;
}
