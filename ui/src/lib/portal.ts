import type {
  DropError,
  DropReport,
  InstalledMod,
  PlannedMod,
  PortalInstall,
  PortalSearchHit,
} from "@/bindings";

/** Results the backend returns per page (see `PortalSearchPage::page_size`). */
export const PORTAL_PAGE_SIZE = 50;

/** How long the search box waits after a keystroke before asking the backend. */
export const SEARCH_DELAY_MS = 300;

export type HitBadge = "update" | "installed" | null;

/** The badge a result shows: a newer release wins over "installed". */
export function hitBadge(
  hit: Pick<PortalSearchHit, "installed_version" | "update_available">,
): HitBadge {
  if (hit.update_available) return "update";
  return hit.installed_version ? "installed" : null;
}

/** How many pages `total` results make, at least one. */
export function pageCount(total: number, pageSize: number = PORTAL_PAGE_SIZE): number {
  return Math.max(1, Math.ceil(total / pageSize));
}

/** Keeps `page` inside `1..=pageCount`. */
export function clampPage(page: number, total: number): number {
  return Math.min(Math.max(1, page), pageCount(total));
}

/** The paths that look like zip files, in the order given and without repeats. */
export function zipPaths(paths: string[]): string[] {
  const zips = paths.filter((path) => path.toLowerCase().endsWith(".zip"));
  return [...new Set(zips)];
}

/** The last segment of a Windows or POSIX path. */
export function fileLabel(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

/** Downloads as a short number (`1.2K`), in the language of the interface. */
export function formatDownloads(count: number, locale?: string): string {
  return new Intl.NumberFormat(locale, { notation: "compact", maximumFractionDigits: 1 }).format(
    count,
  );
}

/** `name version`, as a toast lists an installed mod. */
export function modLabel(mod: Pick<InstalledMod, "name" | "version">): string {
  return `${mod.name} ${mod.version}`;
}

/** The names a list of installed mods goes by in a message. */
export function installedNames(mods: InstalledMod[]): string {
  return mods.map(modLabel).join(", ");
}

export type DropErrorKind = DropError["kind"];

/** One file that couldn't be installed, with the reason's kind and its detail if it has one. */
export type DropFailure = { path: string; kind: DropErrorKind; detail: string };

export type DropSummary = {
  installed: InstalledMod[];
  failed: DropFailure[];
  /** File names the plan still needs. */
  missing: string[];
};

/** Splits a drop report into what was installed, what failed and what is still missing. */
export function summarizeDrop(report: DropReport): DropSummary {
  const installed: InstalledMod[] = [];
  const failed: DropFailure[] = [];
  for (const file of report.files) {
    if (file.installed) installed.push(file.installed);
    else if (file.error) {
      const detail = "detail" in file.error ? file.error.detail : "";
      failed.push({ path: file.path, kind: file.error.kind, detail });
    }
  }
  return { installed, failed, missing: report.still_missing };
}

/** The zips a plan asks the user to bring: file name and the page to get it from. */
export function neededZips(mods: PlannedMod[]): { fileName: string; pageUrl: string }[] {
  return mods.map((mod) => ({ fileName: mod.file_name, pageUrl: mod.page_url }));
}

/** What a one-click install ended in. */
export type InstallOutcome =
  { kind: "done"; installed: InstalledMod[] } | { kind: "needsSession"; installed: InstalledMod[] };

/** Reduces the backend's answer; a session that ran out still reports what it did install. */
export function installOutcome(result: PortalInstall): InstallOutcome {
  if (result.kind === "Installed") return { kind: "done", installed: result.mods };
  return { kind: "needsSession", installed: result.installed };
}
