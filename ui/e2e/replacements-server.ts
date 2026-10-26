import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { gzipSync } from "node:zlib";

/** One rule of the Use This Instead database, with only the fields the app reads. */
export type ReplacementRule = {
  oldPackageId: string;
  newPackageId: string;
  newName: string;
  newWorkshopId: string;
};

export type ReplacementsServer = {
  /** URL to give the app (`OXISORT_REPLACEMENTS_URL`). */
  url: string;
  /** How many times the app downloaded the file. */
  downloads: () => number;
  close: () => Promise<void>;
};

/** Where nothing listens, so the app never reaches the real database in tests. */
export const UNREACHABLE_REPLACEMENTS_URL = "http://127.0.0.1:1/replacements.json.gz";

/** A local stand-in for the database's `replacements.json.gz`, serving `rules`. */
export async function startReplacementsServer(
  rules: ReplacementRule[],
): Promise<ReplacementsServer> {
  let downloads = 0;
  const body = gzipSync(JSON.stringify({ rules }));
  const server: Server = createServer((_request, response) => {
    downloads += 1;
    response.setHeader("Content-Type", "application/gzip");
    response.end(body);
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}/replacements.json.gz`,
    downloads: () => downloads,
    close: () => new Promise<void>((resolve) => server.close(() => resolve())),
  };
}
