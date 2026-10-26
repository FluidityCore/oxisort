import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";

/** One Workshop item as Steam's GetPublishedFileDetails reports it. */
export type SteamItem = { id: string; title: string; time_updated: number };

export type SteamApi = {
  /** Base URL to give the app (`OXISORT_STEAM_API_URL`). */
  url: string;
  /** Body of every request the app made. */
  requests: string[];
  close: () => Promise<void>;
};
export type SteamCollection = { id: string; children: string[] };

/** Where nothing listens, so a request fails at once and never reaches the real Steam. */
export const UNREACHABLE_STEAM_URL = "http://127.0.0.1:1";

/** Item ids in a form-encoded `publishedfileids[i]=...` request body. */
function requestedIds(body: string): string[] {
  return [...new URLSearchParams(body)]
    .filter(([key]) => key.startsWith("publishedfileids["))
    .map(([, id]) => id);
}

/** Answers like Steam: the known items, and `result: 9` for the others. */
function reply(items: SteamItem[], ids: string[]): string {
  const details = ids.map((id) => {
    const item = items.find((candidate) => candidate.id === id);
    return item
      ? { publishedfileid: id, result: 1, title: item.title, time_updated: item.time_updated }
      : { publishedfileid: id, result: 9 };
  });
  return JSON.stringify({
    response: { result: 1, resultcount: details.length, publishedfiledetails: details },
  });
}

/** A local stand-in for Steam's Web API, serving `items`. */
export async function startSteamApi(
  items: SteamItem[],
  collections: SteamCollection[] = [],
): Promise<SteamApi> {
  const requests: string[] = [];
  const server: Server = createServer((request, response) => {
    let body = "";
    request.on("data", (chunk: Buffer) => (body += chunk.toString()));
    request.on("end", () => {
      requests.push(body);
      response.setHeader("Content-Type", "application/json");
      if (request.url?.includes("GetCollectionDetails")) {
        const id = requestedIds(body)[0];
        const collection = collections.find((entry) => entry.id === id);
        response.end(
          JSON.stringify({
            response: {
              collectiondetails: [
                {
                  result: collection ? 1 : 9,
                  children:
                    collection?.children.map((publishedfileid) => ({ publishedfileid })) ?? [],
                },
              ],
            },
          }),
        );
      } else {
        response.end(reply(items, requestedIds(body)));
      }
    });
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}`,
    requests,
    close: () => new Promise<void>((resolve) => server.close(() => resolve())),
  };
}
