import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";

export type RentryServer = { url: string; uploads: string[]; close: () => Promise<void> };
export const UNREACHABLE_RENTRY_URL = "http://127.0.0.1:1";

export async function startRentryServer(list: string): Promise<RentryServer> {
  const uploads: string[] = [];
  const server: Server = createServer((request, response) => {
    if (request.url === "/example/raw") {
      response.end(list);
      return;
    }
    if (request.url === "/") {
      response.setHeader("Set-Cookie", "csrftoken=test-token; Path=/");
      response.end("ok");
      return;
    }
    let body = "";
    request.on("data", (chunk: Buffer) => {
      body += chunk.toString();
    });
    request.on("end", () => {
      const params = new URLSearchParams(body);
      if (
        request.url !== "/api/new" ||
        request.headers.cookie !== "csrftoken=test-token" ||
        params.get("csrfmiddlewaretoken") !== "test-token"
      ) {
        response.writeHead(400).end();
        return;
      }
      uploads.push(params.get("text") ?? "");
      response.setHeader("Content-Type", "application/json");
      response.end(
        JSON.stringify({ status: "200", url: "https://rentry.co/shared", edit_code: "edit-123" }),
      );
    });
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}`,
    uploads,
    close: () => new Promise<void>((resolve) => server.close(() => resolve())),
  };
}
