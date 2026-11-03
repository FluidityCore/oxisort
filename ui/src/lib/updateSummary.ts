import type { AvailableUpdates, DownloadStatus, UpdateAllReport } from "@/bindings";

/** What "update all" did, in names the user knows. */
export type UpdateSummary = {
  /** Mods now on their latest version. */
  updated: string[];
  /** Mods Steam was asked to download; it finishes them in the background. */
  requested: string[];
  failed: { name: string; reason: string }[];
};

/** The Workshop titles of the mods being updated, by Workshop id. */
export type Titles = Record<string, string>;

/** How many mods have an update. */
export function updateCount(available: AvailableUpdates): number {
  return available.workshop.length + available.github.length;
}

/** Whether Workshop items are still downloading when the command returns. */
export function followsSteamCmd(report: UpdateAllReport): boolean {
  return report.workshop.route === "SteamCmd" && report.workshop.started.length > 0;
}

/** The summary of what the command itself finished: GitHub and, through Steam, the requests. */
export function summaryOf(report: UpdateAllReport, titles: Titles): UpdateSummary {
  const name = (id: string) => titles[id] ?? id;
  const steam = report.workshop.route === "Steam";
  return {
    updated: report.github.updated,
    requested: steam ? report.workshop.started.map(name) : [],
    failed: [
      ...report.github.failed,
      ...report.workshop.failed.map(({ workshop_id, reason }) => ({
        name: name(workshop_id),
        reason,
      })),
    ],
  };
}

/** `summary` plus how each item of a finished SteamCMD download went. */
export function withSteamCmdResult(
  summary: UpdateSummary,
  status: DownloadStatus,
  titles: Titles,
  unfinished: string,
): UpdateSummary {
  const name = (id: string) => titles[id] ?? id;
  const items = status.items;
  const failures = items
    .filter((item) => item.state !== "Downloaded")
    .map((item) => ({ name: name(item.id), reason: item.detail ?? status.error ?? unfinished }));
  return {
    updated: [
      ...summary.updated,
      ...items.filter((item) => item.state === "Downloaded").map((item) => name(item.id)),
    ],
    requested: summary.requested,
    failed: [...summary.failed, ...failures],
  };
}
