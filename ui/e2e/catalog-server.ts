import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";

/** One Workshop item as RimSort's Steam Workshop Database (`steamDB.json`) lists it. */
export type CatalogItem = {
  name?: string;
  steamName?: string;
  packageId?: string;
  dependencies?: Record<string, [string, string]>;
  tags?: { tag: string }[];
  /** Set when the community advises against downloading the mod. */
  blacklist?: { value: boolean; comment?: string };
};

/** The database file: items keyed by published file id. */
export type Catalog = { version: number; database: Record<string, CatalogItem> };

export type CatalogServer = {
  /** Address to give the app (`OXISORT_CATALOG_URL`). */
  url: string;
  /** How many times the app downloaded the catalog. */
  downloads: () => number;
  close: () => Promise<void>;
};

/** Where nothing listens, so a download fails at once and never reaches the real database. */
export const UNREACHABLE_CATALOG_URL = "http://127.0.0.1:1/steamDB.json";

/** A local stand-in for the Steam Workshop Database download. */
export async function startCatalogServer(catalog: Catalog): Promise<CatalogServer> {
  let downloads = 0;
  const body = JSON.stringify(catalog);
  const server: Server = createServer((_request, response) => {
    downloads += 1;
    response.setHeader("Content-Type", "application/json");
    response.end(body);
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}/steamDB.json`,
    downloads: () => downloads,
    close: () => new Promise<void>((resolve) => server.close(() => resolve())),
  };
}
