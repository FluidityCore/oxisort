import { writeFile, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { join } from "node:path";

import { expect, test, type App } from "./app";
import { readSettings } from "./sandbox";
import { chooseMenuItem, chooseOption, settingsDialog, settingsTab } from "./ui";

const RULES = JSON.stringify({ rules: { "test.mod.a": { loadTop: { value: true } } } });

const KIND_LABELS = { default: "Default source", url: "Custom URL", file: "Local file" };

async function saveSource(app: App, kind: "url" | "file", value: string): Promise<void> {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Databases");
  const dialog = settingsDialog(app.page);
  await chooseOption(
    dialog.getByRole("combobox", { name: "Community rules source" }),
    KIND_LABELS[kind],
  );
  const field = kind === "url" ? "Community rules URL" : "Community rules file";
  await dialog.getByRole("textbox", { name: field }).fill(value);
  await dialog.getByRole("button", { name: "Save Community rules source" }).click();
  await expect(app.page.getByText("Community rules source saved")).toBeVisible();
  await app.page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

async function cachedRules(app: App): Promise<string> {
  return readFile(join(app.sandbox.configDir, "rimworld", "community-rules.json"), "utf8").catch(
    () => "",
  );
}

test("a custom URL is used when updating rules", async ({ app }) => {
  let requests = 0;
  const server = createServer((_request, response) => {
    requests += 1;
    response.setHeader("Content-Type", "application/json");
    response.end(RULES);
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  try {
    const { port } = server.address() as AddressInfo;
    await saveSource(app, "url", `http://127.0.0.1:${port}/rules.json`);
    await chooseMenuItem(app.page, "Rules", /^Update community rules/);
    await expect.poll(() => cachedRules(app)).toBe(RULES);
    expect(requests).toBe(1);
    expect((await readSettings(app.sandbox)).community_rules_source).toEqual({
      kind: "url",
      value: `http://127.0.0.1:${port}/rules.json`,
    });
  } finally {
    await new Promise<void>((resolve) => server.close(() => resolve()));
  }
});

test("an invalid URL shows an inline error", async ({ app }) => {
  await chooseMenuItem(app.page, "File", "Settings…");
  await settingsTab(app.page, "Databases");
  const dialog = settingsDialog(app.page);
  await chooseOption(
    dialog.getByRole("combobox", { name: "Community rules source" }),
    KIND_LABELS.url,
  );
  await dialog.getByRole("textbox", { name: "Community rules URL" }).fill("file:///rules.json");
  await dialog.getByRole("button", { name: "Save Community rules source" }).click();
  await expect(dialog.getByText(/valid http:\/\/ or https:\/\/ URL/)).toBeVisible();
  await expect(dialog).toBeVisible();
});

test("a local rules file is cached when updating", async ({ app }) => {
  const path = join(app.sandbox.root, "custom-rules.json");
  await writeFile(path, RULES, "utf8");
  await saveSource(app, "file", path);
  await chooseMenuItem(app.page, "Rules", /^Update community rules/);
  await expect.poll(() => cachedRules(app)).toBe(RULES);
});
