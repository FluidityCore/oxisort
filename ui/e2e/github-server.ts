import { execFileSync } from "node:child_process";
import { createServer, type Server } from "node:http";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import type { AddressInfo } from "node:net";
import { join } from "node:path";

/** One zip file of a release, holding a mod called `modName`. */
export type GithubAsset = { name: string; modName: string; packageId: string };

/** One release of the repository the stand-in serves. */
export type GithubRelease = {
  tag: string;
  title?: string;
  prerelease?: boolean;
  draft?: boolean;
  assets: GithubAsset[];
};

export type GithubApi = {
  /** Base URL to give the app (`OXISORT_GITHUB_API_URL`). */
  url: string;
  /** Path of every request the app made. */
  requests: string[];
  /** `User-Agent` of every API request. */
  agents: string[];
  close: () => Promise<void>;
};

/** Where nothing listens, so a request fails at once and never reaches the real GitHub. */
export const UNREACHABLE_GITHUB_URL = "http://127.0.0.1:1";

// Git Bash's GNU tar can't write zips; Windows ships bsdtar in System32.
const tarProgram =
  process.platform === "win32"
    ? join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe")
    : "tar";

/** Writes a zip with the mod inside a wrapper folder, like the ones GitHub builds. */
async function writeZip(root: string, file: string, asset: GithubAsset): Promise<void> {
  const source = join(root, `github-${file}`);
  await mkdir(join(source, "Wrapped", "About"), { recursive: true });
  await writeFile(
    join(source, "Wrapped", "About", "About.xml"),
    `<ModMetaData><name>${asset.modName}</name><packageId>${asset.packageId}</packageId></ModMetaData>`,
  );
  execFileSync(tarProgram, ["-a", "-cf", join(root, file), "-C", source, "Wrapped"]);
}

function fileName(tag: string, asset: GithubAsset): string {
  return `github-${tag}-${asset.name}`;
}

function describe(release: GithubRelease, origin: string) {
  return {
    tag_name: release.tag,
    name: release.title ?? "",
    draft: release.draft ?? false,
    prerelease: release.prerelease ?? false,
    published_at: "2025-01-01T00:00:00Z",
    assets: release.assets.map((asset) => ({
      name: asset.name,
      size: 100,
      browser_download_url: `${origin}/download/${fileName(release.tag, asset)}`,
    })),
  };
}

/**
 * A local stand-in for GitHub: the releases API of `owner/repo` (newest first,
 * as given) and the zip files they name.
 */
export async function startGithubApi(
  root: string,
  repo: string,
  releases: GithubRelease[],
): Promise<GithubApi> {
  for (const release of releases) {
    for (const asset of release.assets) {
      await writeZip(root, fileName(release.tag, asset), asset);
    }
  }
  const requests: string[] = [];
  const agents: string[] = [];
  const server: Server = createServer((request, response) => {
    const path = request.url ?? "/";
    requests.push(path);
    if (path.startsWith("/download/")) {
      const file = join(root, decodeURIComponent(path.slice("/download/".length)));
      void readFile(file).then(
        (bytes) => response.end(bytes),
        () => response.writeHead(404).end(),
      );
      return;
    }
    agents.push(request.headers["user-agent"] ?? "");
    if (!path.startsWith(`/repos/${repo}/releases`)) {
      response.writeHead(404).end("{}");
      return;
    }
    response.setHeader("Content-Type", "application/json");
    const origin = `http://${request.headers.host ?? ""}`;
    response.end(JSON.stringify(releases.map((release) => describe(release, origin))));
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}`,
    requests,
    agents,
    close: () => new Promise<void>((resolve) => server.close(() => resolve())),
  };
}
