import { createDecipheriv, pbkdf2Sync } from "node:crypto";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { inflateRawSync } from "node:zlib";

export type PrivateBinUpload = {
  headers: Record<string, string | string[] | undefined>;
  body: string;
};

export type PrivateBinServer = {
  /** Base URL to give the app (`OXISORT_PRIVATEBIN_URL`). */
  url: string;
  /** Every paste the app posted. */
  uploads: PrivateBinUpload[];
  close: () => Promise<void>;
};

/** Where nothing listens, so a test never uploads a log to the real service. */
export const UNREACHABLE_PRIVATEBIN_URL = "http://127.0.0.1:1";

/** The id the stand-in gives every paste. */
export const PASTE_ID = "fakepaste";

/** A local stand-in for a PrivateBin server: keeps what it is sent and answers like the real one. */
export async function startPrivateBinServer(): Promise<PrivateBinServer> {
  const uploads: PrivateBinUpload[] = [];
  const server: Server = createServer((request, response) => {
    let body = "";
    request.on("data", (chunk: Buffer) => {
      body += chunk.toString();
    });
    request.on("end", () => {
      const valid =
        request.method === "POST" && request.headers["x-requested-with"] === "JSONHttpRequest";
      response.setHeader("Content-Type", "application/json");
      if (!valid) {
        response.end(JSON.stringify({ status: 1, message: "Invalid request" }));
        return;
      }
      uploads.push({ headers: request.headers, body });
      response.end(JSON.stringify({ status: 0, id: PASTE_ID, deletetoken: "unused" }));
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

const BASE58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

function fromBase58(text: string): Buffer {
  let value = 0n;
  for (const char of text) value = value * 58n + BigInt(BASE58.indexOf(char));
  return Buffer.from(value.toString(16).padStart(64, "0"), "hex");
}

/** Opens a posted paste the way PrivateBin's page does with the key in the link's fragment. */
export function decryptPaste(body: string, key: string): string {
  const paste = JSON.parse(body) as { adata: [string[], ...unknown[]]; ct: string };
  const [iv, salt, iterations] = paste.adata[0];
  const derived = pbkdf2Sync(
    fromBase58(key),
    Buffer.from(salt ?? "", "base64"),
    Number(iterations),
    32,
    "sha256",
  );
  const sealed = Buffer.from(paste.ct, "base64");
  const decipher = createDecipheriv("aes-256-gcm", derived, Buffer.from(iv ?? "", "base64"));
  decipher.setAAD(Buffer.from(JSON.stringify(paste.adata)));
  decipher.setAuthTag(sealed.subarray(sealed.length - 16));
  const compressed = Buffer.concat([
    decipher.update(sealed.subarray(0, sealed.length - 16)),
    decipher.final(),
  ]);
  return (JSON.parse(inflateRawSync(compressed).toString("utf8")) as { paste: string }).paste;
}
