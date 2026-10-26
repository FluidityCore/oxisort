import { execFileSync, spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, normalize } from "node:path";

import { expect, test } from "./app";
import { modRow } from "./ui";

test.use({ dialogFile: "install.zip" });

// Git Bash's GNU tar can't write zips; Windows ships bsdtar in System32.
const tarProgram =
  process.platform === "win32"
    ? join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe")
    : "tar";

const about = (id: string) =>
  `<ModMetaData><name>Installed Test Mod</name><packageId>${id}</packageId></ModMetaData>`;

async function archive(root: string, valid: boolean): Promise<string> {
  const dir = join(root, "zip-source", "Wrapped");
  await mkdir(join(dir, valid ? "About" : "Empty"), { recursive: true });
  await writeFile(
    join(dir, valid ? "About/About.xml" : "Empty/readme.txt"),
    valid ? about("test.mod.zipped") : "invalid",
  );
  const zip = join(root, "install.zip");
  execFileSync(tarProgram, ["-a", "-cf", zip, "-C", join(root, "zip-source"), "Wrapped"]);
  return zip;
}

async function serve(root: string): Promise<{ url: string; close: () => Promise<void> }> {
  const server = createServer(async (request, response) => {
    const path = normalize(join(root, decodeURIComponent(request.url ?? "/")));
    if (!path.startsWith(root)) {
      response.writeHead(403).end();
      return;
    }
    try {
      response.end(await readFile(path));
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const address = server.address();
  if (!address || typeof address === "string") throw new Error("No HTTP address");
  return {
    url: `http://127.0.0.1:${address.port}`,
    close: () => new Promise((resolve) => server.close(() => resolve())),
  };
}

async function installUrl(
  page: import("@playwright/test").Page,
  kind: string,
  url: string,
): Promise<void> {
  await page.getByRole("button", { name: "Add mod…" }).click();
  await page.getByRole("menuitem", { name: kind }).click();
  await page.getByRole("textbox", { name: "Mod URL" }).fill(url);
  await page.getByRole("button", { name: "Install", exact: true }).click();
}

test("installs a zip selected from a file", async ({ app }) => {
  await archive(app.sandbox.root, true);
  await app.page.getByRole("button", { name: "Add mod…" }).click();
  await app.page.getByRole("menuitem", { name: "Zip file" }).click();
  await expect(modRow(app.page, "inactive", "test.mod.zipped")).toBeVisible();
  await app.page.getByRole("button", { name: "Add mod…" }).click();
  await app.page.getByRole("menuitem", { name: "Zip file" }).click();
  await expect(app.page.getByText("Mod folder already exists")).toBeVisible();
});

test("installs a zip from an HTTP URL", async ({ app }) => {
  await archive(app.sandbox.root, true);
  const server = await serve(app.sandbox.root);
  try {
    await installUrl(app.page, "Zip URL", `${server.url}/install.zip`);
    await expect(modRow(app.page, "inactive", "test.mod.zipped")).toBeVisible();
  } finally {
    await server.close();
  }
});

test("rejects a zip without a scannable mod", async ({ app }) => {
  await archive(app.sandbox.root, false);
  await app.page.getByRole("button", { name: "Add mod…" }).click();
  await app.page.getByRole("menuitem", { name: "Zip file" }).click();
  await expect(app.page.getByText("does not contain a scannable mod")).toBeVisible();
});

test("clones and updates a Git mod from a local bare repository", async ({ app }) => {
  test.skip(spawnSync("git", ["--version"]).status !== 0, "git is not installed");
  const bare = join(app.sandbox.root, "repo.git");
  const work = join(app.sandbox.root, "git-work");
  const git = (...args: string[]) => execFileSync("git", args, { cwd: work });
  execFileSync("git", ["init", "--bare", bare]);
  await mkdir(join(work, "About"), { recursive: true });
  git("init");
  git("config", "user.email", "test@example.invalid");
  git("config", "user.name", "E2E Test");
  await writeFile(join(work, "About", "About.xml"), about("test.mod.git"));
  git("add", ".");
  git("commit", "-m", "fixture");
  git("remote", "add", "origin", bare);
  git("push", "origin", "HEAD:main");
  execFileSync("git", ["symbolic-ref", "HEAD", "refs/heads/main"], { cwd: bare });
  await installUrl(app.page, "Git repository", "https://example.invalid/oxisort-test-repo.git");
  await expect(modRow(app.page, "inactive", "test.mod.git")).toBeVisible();
  await modRow(app.page, "inactive", "test.mod.git").click({ button: "right" });
  await app.page.getByRole("menuitem", { name: "Update from Git" }).click();
  await expect(app.page.getByText("Updated from Git")).toBeVisible();
});
