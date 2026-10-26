import type { CatalogEntry, CatalogStatus } from "@/bindings";

export type { CatalogEntry, CatalogStatus };

/** What the remote catalog knows about some mods, by mod id. */
export type CatalogEntries = Record<string, CatalogEntry>;

/** e.g. "57502 mods · updated 23/10/2026". */
export function describeCatalog(status: CatalogStatus | null): string {
  if (!status) return "Not downloaded yet.";
  const date = new Date(status.downloaded_at * 1000).toLocaleDateString();
  return `${status.mod_count} mods · updated ${date}`;
}

/** The catalog's name for `id`, or `id` itself when unknown. */
export function catalogName(catalog: CatalogEntries, id: string): string {
  return catalog[id]?.name ?? id;
}
