import { expect, test } from "@playwright/test";

import { MOD_OPTIONS, optionIds, workshopIdOf } from "./modOptions";
import type { Mod } from "./types";

function mod(id: string, source: string, item?: string): Mod {
  return {
    id: { game: "rimworld", id },
    name: id,
    version: null,
    description: null,
    url: null,
    preview: null,
    authors: [],
    path: `/mods/${id}`,
    source,
    supported_versions: [],
    requires: [],
    alternatives: {},
    load_after: [],
    load_before: [],
    incompatible_with: [],
    extra: { workshop_id: item ?? null },
  } as Mod;
}

const OFFICIAL = mod("core", "official");
const SHARED = mod("shared", "workshop", "11");
const CMD = mod("cmd", "local", "22");
const MINE = mod("mine", "local", "33");
const PLAIN = mod("plain", "local");
const ALL = [OFFICIAL, SHARED, CMD, MINE, PLAIN];

test.describe("mod options", () => {
  test("each option takes the mods it can act on and never the official ones", () => {
    expect(optionIds(ALL, ["cmd"], true)).toEqual({
      deleteKeepDds: ["cmd", "mine", "plain"],
      deleteAndUnsubscribe: ["shared"],
      resubscribe: ["shared"],
      redownload: ["cmd"],
      toLocal: ["shared", "cmd"],
      toWorkshop: ["mine"],
      toSteamCmd: ["mine"],
    });
  });

  test("a game that isn't on Steam only offers to delete keeping textures", () => {
    const options = optionIds(ALL, ["cmd"], false);
    expect(options.deleteKeepDds).toEqual(["cmd", "mine", "plain"]);
    for (const option of MOD_OPTIONS.filter((option) => option !== "deleteKeepDds"))
      expect(options[option]).toEqual([]);
  });

  test("only a valid published file id counts as a Workshop id", () => {
    expect(workshopIdOf(SHARED)).toBe("11");
    expect(workshopIdOf(PLAIN)).toBeNull();
    expect(workshopIdOf(mod("odd", "local", "../x"))).toBeNull();
  });
});
