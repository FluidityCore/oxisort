import type { DownloadedMod } from "@/bindings";

/** How often the Downloads folder is looked at while the setting is on. */
export const DOWNLOADS_POLL_MS = 4000;

/** Zips that appeared this long before the watcher started still count (a download just finished). */
export const DOWNLOADS_GRACE_SECS = 60;

/** The time from which zips are new, in seconds since the epoch. */
export function watchSince(nowMs: number): number {
  return Math.max(0, Math.floor(nowMs / 1000) - DOWNLOADS_GRACE_SECS);
}

/** The zips not offered yet (or ignored), once each; the caller remembers what it offers. */
export function freshOffers(found: DownloadedMod[], seen: ReadonlySet<string>): DownloadedMod[] {
  const paths = new Set<string>();
  return found.filter((mod) => {
    if (seen.has(mod.path) || paths.has(mod.path)) return false;
    paths.add(mod.path);
    return true;
  });
}
