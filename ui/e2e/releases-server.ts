import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";

export type ReleasesServer = {
  url: string;
  requests: () => number;
  close: () => Promise<void>;
};

export async function startReleasesServer(tag: string): Promise<ReleasesServer> {
  let requests = 0;
  const server: Server = createServer((_request, response) => {
    requests += 1;
    response.setHeader("Content-Type", "application/json");
    response.end(
      JSON.stringify({
        tag_name: tag,
        html_url: `https://github.com/FluidityCore/oxisort/releases/tag/${tag}`,
      }),
    );
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}/releases/latest`,
    requests: () => requests,
    close: () => new Promise<void>((resolve) => server.close(() => resolve())),
  };
}
