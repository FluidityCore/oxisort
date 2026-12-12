import { expect, test } from "@playwright/test";

import {
  MOD_OPTIONS,
  descriptionKey,
  itemOf,
  optionIds,
  workshopIdOf,
  workshopSiblings,
} from "./modOptions";
import type { Mod, ModsById } from "./types";

function mod(id: string, source: string, item?: string): Mod {
  return {
    id: { game: "rimworld", id },
    name: id,
    version: null,
    description: null,
    summary: null,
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
const CMD = mod("cmd", "local");
const MINE = mod("mine", "local", "33");
const PLAIN = mod("plain", "local");
const ALL = [OFFICIAL, SHARED, CMD, MINE, PLAIN];

test.describe("mod options", () => {
  test("each option takes the mods it can act on and never the official ones", () => {
    expect(optionIds(ALL, { cmd: "22" }, { steam: true, textures: true })).toEqual({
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
    const options = optionIds(ALL, { cmd: "22" }, { steam: false, textures: true });
    expect(options.deleteKeepDds).toEqual(["cmd", "mine", "plain"]);
    for (const option of MOD_OPTIONS.filter((option) => option !== "deleteKeepDds"))
      expect(options[option]).toEqual([]);
  });

  test("a game whose textures aren't optimized has no textures to keep", () => {
    const withTextures = optionIds(ALL, { cmd: "22" }, { steam: true, textures: true });
    const options = optionIds(ALL, { cmd: "22" }, { steam: true, textures: false });
    expect(options).toEqual({ ...withTextures, deleteKeepDds: [] });
  });

  test("resubscribing and re-downloading say they keep the .dds textures only where they do", () => {
    expect(descriptionKey("resubscribe", true)).toBe("mods.options.resubscribe.descriptionKeepDds");
    expect(descriptionKey("redownload", true)).toBe("mods.options.redownload.descriptionKeepDds");
    expect(descriptionKey("resubscribe", false)).toBe("mods.options.resubscribe.description");
    expect(descriptionKey("redownload", false)).toBe("mods.options.redownload.description");
    expect(descriptionKey("toLocal", true)).toBe("mods.options.toLocal.description");
  });

  test("a SteamCMD mod's item is the one it was downloaded from, even without a declared id", () => {
    expect(itemOf(CMD, { cmd: "22" })).toBe("22");
    expect(itemOf(CMD, {})).toBeNull();
    expect(itemOf(SHARED, {})).toBe("11");
  });

  test("only a valid published file id counts as a Workshop id", () => {
    expect(workshopIdOf(SHARED)).toBe("11");
    expect(workshopIdOf(PLAIN)).toBeNull();
    expect(workshopIdOf(mod("odd", "local", "../x"))).toBeNull();
  });
});

test.describe("workshop siblings", () => {
  // One Workshop item holding three mods, a local mod that declares the same item, and another item.
  const IN_ITEM = ["view", "server", "camera"].map((id) => mod(id, "workshop", "30"));
  const COPY = mod("copy", "local", "30");
  const MODS: ModsById = Object.fromEntries(
    [...IN_ITEM, COPY, SHARED, PLAIN].map((found) => [found.id.id, found]),
  );

  const siblings = (ids: string[]) => workshopSiblings(ids, MODS).map((found) => found.id.id);

  test("are the other Workshop mods of the items being unsubscribed from", () => {
    expect(siblings(["view"])).toEqual(["server", "camera"]);
    expect(siblings(["view", "shared"])).toEqual(["server", "camera"]);
  });

  test("leave out the mods already picked", () => {
    expect(siblings(["view", "camera"])).toEqual(["server"]);
    expect(siblings(["view", "server", "camera"])).toEqual([]);
  });

  test("are none for an item with a single mod, or for a mod that isn't from the Workshop", () => {
    expect(siblings(["shared"])).toEqual([]);
    expect(siblings(["copy"])).toEqual([]);
    expect(siblings(["plain", "ghost"])).toEqual([]);
  });
});
