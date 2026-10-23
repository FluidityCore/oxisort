import { readFile } from "node:fs/promises";
import { join, dirname } from "node:path";

import { expect, test } from "./app";
import { INITIAL_ACTIVE, activeIds, backups, modsConfigXml } from "./sandbox";
import { button } from "./ui";

const SORTED = ["ludeon.rimworld", "ludeon.rimworld.biotech", "test.mod.workshop", "test.mod.a"];

test("Save writes the new order and backs up the previous file", async ({ app }) => {
  await button(app.page, "Sort").click();
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();

  const saved = await readFile(app.sandbox.modsConfigPath, "utf8");
  expect(activeIds(saved)).toEqual(SORTED);
  expect(saved.startsWith("﻿")).toBe(true);
  expect(saved.replace(/\r\n/g, "")).not.toContain("\n");
  expect(saved).toBe(modsConfigXml(SORTED));

  const [backup, ...others] = await backups(app.sandbox);
  expect(others).toHaveLength(0);
  const previous = await readFile(join(dirname(app.sandbox.modsConfigPath), backup), "utf8");
  expect(previous).toBe(modsConfigXml(INITIAL_ACTIVE));
  await expect(app.page.getByLabel("Unsaved changes")).toHaveCount(0);
});

test("saving an unchanged list leaves the file byte-identical", async ({ app }) => {
  const before = await readFile(app.sandbox.modsConfigPath);
  await button(app.page, /^Save/).click();
  await expect(app.page.getByText("Saved 4 active mods")).toBeVisible();
  expect((await readFile(app.sandbox.modsConfigPath)).equals(before)).toBe(true);
});
