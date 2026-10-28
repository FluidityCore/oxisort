import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";

export type NoVersionWarningServer = {
  /** URL to give the app (`OXISORT_NO_VERSION_WARNING_URL`). */
  url: string;
  /** How many times the app downloaded the file. */
  downloads: () => number;
  close: () => Promise<void>;
};

/** Where nothing listens, so the app never reaches the real list in tests. */
export const UNREACHABLE_NO_VERSION_WARNING_URL = "http://127.0.0.1:1/ModIdsToFix.xml";

/** A local stand-in for the list's `ModIdsToFix.xml`, naming the mods in `ids`. */
export async function startNoVersionWarningServer(ids: string[]): Promise<NoVersionWarningServer> {
  let downloads = 0;
  const items = ids.map((id) => `  <li>${id}</li>`).join("\n");
  const body = `<?xml version="1.0" encoding="utf-8"?>\n<ModIdsToFix>\n${items}\n</ModIdsToFix>\n`;
  const server: Server = createServer((_request, response) => {
    downloads += 1;
    response.setHeader("Content-Type", "application/xml");
    response.end(body);
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}/ModIdsToFix.xml`,
    downloads: () => downloads,
    close: () => new Promise<void>((resolve) => server.close(() => resolve())),
  };
}
