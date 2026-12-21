import { expect, test } from "@playwright/test";

import { attributeEntries, indexLogMods } from "./logAttribution";
import { comparisonBaseline, previousLog } from "./logComparison";
import {
  collectEntries,
  filterEntries,
  groupEntries,
  isTraceLine,
  markNewEntries,
  normalizeLogText,
} from "./logEntries";
import { classify, compileRules, exportText, stepError } from "./logLines";
import { entryRows, exportEntries, type LogExpansion } from "./logRows";

const MATCHER = compileRules({
  key_conflicts: [],
  mod_problems: [],
  known_issues: [{ id: "fake", pattern: "fake failure" }],
});
const entries = (...text: string[]) => collectEntries(text.map((line) => classify(line, MATCHER)));
const CLOSED: LogExpansion = { allTraces: false, traces: new Set(), groups: new Set() };
const FILTER = { kind: "all" as const, search: "", mod: [] };
const MODS = indexLogMods([
  { id: "author.combat", name: "Combat Extended" },
  { id: "alpha.mod", name: "Alpha" },
]);

test("identical headers group consecutive and distant occurrences in first-seen order", () => {
  const grouped = groupEntries(entries("Error A", "Error A", "Info", "Error B", "Error A"));
  expect(grouped.map((entry) => entry.text)).toEqual(["Error A", "Info", "Error B"]);
  expect(grouped[0]?.occurrences.map((occurrence) => occurrence.number)).toEqual([1, 2, 5]);
  expect(stepError(grouped, 0, 1)).toBe(2);
  expect(stepError(grouped, 2, 1)).toBe(0);
});

test("grouping never mutates the source entries or loses different traces", () => {
  const source = entries(
    "Exception: failed",
    "  at Alpha.Run()",
    "Info",
    "Exception: failed",
    "  at Beta.Run()",
  );
  const grouped = groupEntries(source);
  expect(source[0]?.occurrences).toHaveLength(1);
  expect(grouped[0]?.occurrences).toHaveLength(2);
  expect(filterEntries(grouped, { ...FILTER, search: "beta.run" }, "", false)).toHaveLength(1);
});

test("generic Unity and .NET stack frames fold under errors, never under normal messages", () => {
  const source = entries(
    "Exception: failed",
    "  at Library.Run()",
    "UnityEngine.StackTraceUtility:ExtractStackTrace ()",
    "Engine.Log:Error (object)",
    "Library.Service.Run ()",
    "Finished",
    "  at NotAnError.Run()",
  );
  expect(source).toHaveLength(3);
  expect(source[0]?.occurrences[0]?.lines).toHaveLength(5);
  expect(isTraceLine("  --- End of inner exception stack trace ---")).toBe(true);
  expect(isTraceLine("   ---> System.InvalidOperationException: failed")).toBe(true);
  expect(isTraceLine("An ordinary line")).toBe(false);
  expect(entryRows(source, CLOSED)).toHaveLength(3);
  expect(entryRows(source, { ...CLOSED, allTraces: true })).toHaveLength(7);
});

test("search and mod filters see hidden trace text, including namespaces without spaces", () => {
  const source = attributeEntries(
    entries("Error: failed", "  at CombatExtended.Service.Run()", "Warning: unrelated"),
    MODS,
  );
  expect(
    filterEntries(source.entries, { ...FILTER, search: "service.run" }, "", false),
  ).toHaveLength(1);
  expect(filterEntries(source.entries, FILTER, "author.combat", false)).toHaveLength(1);
  expect(source.errors).toEqual([
    { id: "author.combat", name: "Combat Extended", errors: 1, installed: true },
  ]);
});

test("attribution counts errors and exceptions once, including labels, ids and trace mentions", () => {
  const source = attributeEntries(
    entries(
      "[Combat Extended] Error: failed",
      "  at CombatExtended.Service.Run()",
      "alpha.mod Exception",
      "[Unknown Tool] Error: failed",
      "Warning: Alpha",
      "Alpha Error",
      "Alpha Error",
    ),
    MODS,
  );
  expect(source.errors.map((mod) => [mod.name, mod.errors])).toEqual([
    ["Alpha", 3],
    ["Combat Extended", 1],
    ["Unknown Tool", 1],
  ]);
  expect(source.errors.at(-1)?.installed).toBe(false);
  const unknown = source.errors.at(-1)?.id ?? "";
  expect(filterEntries(source.entries, FILTER, unknown, false)).toHaveLength(1);
  expect(attributeEntries(entries("Error: Alphabet"), MODS).errors).toHaveLength(0);
});

test("mod names containing regex characters are literal aliases", () => {
  const index = indexLogMods([{ id: "author.c++", name: "C++ (Test)" }]);
  const source = attributeEntries(entries("Error: C++ (Test) failed"), index);
  expect(source.errors[0]?.id).toBe("author.c++");
});

test("a mod named inside a longer mod name isn't blamed for its lines", () => {
  const index = indexLogMods([
    { id: "TestViewpoint", name: "Test Viewpoint" },
    { id: "TestViewpointConstruction", name: "Test Viewpoint: Visible Construction" },
  ]);
  const named = (line: string) => attributeEntries(entries(line), index).entries[0]?.modIds;
  expect(
    named("ERROR: Lua((MOD:Test Viewpoint: Visible Construction)).install> Exception thrown"),
  ).toEqual(["TestViewpointConstruction"]);
  expect(named("ERROR: Test Viewpoint failed after Test Viewpoint: Visible Construction")).toEqual([
    "TestViewpoint",
    "TestViewpointConstruction",
  ]);
});

test("a line that names a mod's folder is attributed to the mod", () => {
  const index = indexLogMods([
    {
      id: "test.mod.workshop",
      name: "Workshop Mod",
      path: "D:/Steam/workshop/content/1/1000000001",
    },
    { id: "test.mod.a", name: "Test Mod A", path: "D:\\Games\\Mods\\TestModA\\" },
  ]);
  const source = attributeEntries(
    entries(
      String.raw`Error: D:\STEAM\workshop\content\1\1000000001\Assets.zip could not be opened`,
      "Error: could not read d:/games/mods/testmoda",
      "Error: D:/Steam/workshop/content/1/10000000012/Assets.zip is not this mod",
    ),
    index,
  );
  expect(source.entries.map((entry) => entry.modIds)).toEqual([
    ["test.mod.workshop"],
    ["test.mod.a"],
    [],
  ]);
});

test("a path the game writes relative to its folder names the mod whose folder ends with it", () => {
  const { modFolders } = compileRules({
    key_conflicts: [],
    mod_problems: [],
    known_issues: [],
    mod_folders: [String.raw`(?:\.\.[\\/]|\$BASE[\\/])(?<folder>Modules[\\/][^\\/]+)[\\/]`],
  });
  const index = indexLogMods(
    [
      {
        id: "test.module",
        name: "Test Module",
        path: String.raw`D:\Games\Game\Modules\TestFolder`,
      },
      { id: "test.workshop", name: "Workshop Module", path: "D:/Steam/content/1/1000000001" },
    ],
    modFolders,
  );
  const source = attributeEntries(
    entries(
      String.raw`Error: could not find ..\..\Modules\TestFolder\bin\Win64_Shipping_Client\Test.dll`,
      "Error: loading $BASE/Modules/testfolder/SubModule.xml",
      String.raw`Error: opening ..\..\Modules\TestFolder2/ModuleData/test.xml`,
      String.raw`Error: Modules\TestFolder\test.xml is missing`,
    ),
    index,
  );
  expect(source.entries.map((entry) => entry.modIds)).toEqual([
    ["test.module"],
    ["test.module"],
    [],
    [],
  ]);
});

test("numeric mod labels are attributed without treating clocks or addresses as mods", () => {
  const source = attributeEntries(
    entries(
      "[1-2-3 Tools] Error: failed",
      "[12:34:56] [Other Tool] Error: failed",
      "[12:34:56] Error: failed",
      "[0xabcdef] Error: failed",
    ),
    MODS,
  );
  expect(source.errors.map((mod) => mod.name)).toEqual(["1-2-3 Tools", "Other Tool"]);
});

test("known issue patterns are case-insensitive and match folded traces", () => {
  const source = entries(
    "Error: failed",
    "  at FakeFailure.Run()",
    "Error: FAKE FAILURE",
    "  at fake failure",
  );
  expect(source[0]?.knownIssues).toEqual([]);
  expect(source[1]?.knownIssues).toEqual(["fake"]);
  expect(source[1]?.occurrences[0]?.lines[1]?.knownIssues).toEqual(["fake"]);
});

test("normalization ignores timestamps, ticks and addresses but keeps meaningful numbers", () => {
  const left = "[12:34:56.123] Error at game tick 123: [0xABCDEF] <aabbccdd> 0x1234";
  const right = "[01:02:03.456] Error at game tick 999: [0x123456] <11223344> 0x5678";
  expect(normalizeLogText(left)).toBe(normalizeLogText(right));
  expect(normalizeLogText("Error at tick: 12 after 30 ticks")).toBe(
    normalizeLogText("Error at tick: 42 after 99 ticks"),
  );
  expect(normalizeLogText("Error: expected 12, got 34")).not.toBe(
    normalizeLogText("Error: expected 56, got 78"),
  );
});

test("comparison marks only unseen warnings and errors and grouping keeps new occurrences", () => {
  const previous = new Set(
    entries("Error at tick 12", "Warning: old").map((entry) => entry.normalized),
  );
  const source = markNewEntries(
    entries("Error at tick 90", "Warning: old", "Warning: new", "Info: new", "Exception: new"),
    previous,
  );
  expect(source.map((entry) => entry.isNew)).toEqual([false, false, true, false, true]);
  expect(filterEntries(source, FILTER, "", true).map((entry) => entry.text)).toEqual([
    "Warning: new",
    "Exception: new",
  ]);
  expect(markNewEntries(source, null).every((entry) => !entry.isNew)).toBe(true);
  const repeated = entries("Error: same", "Error: same");
  if (repeated[1]) repeated[1].isNew = true;
  expect(groupEntries(repeated)[0]?.isNew).toBe(true);
});

test("comparison uses the next older log and normalizes hidden trace frames too", () => {
  const files = ["current.log", "previous.log", "old.log"].map((name, index) => ({
    name,
    modified: 30 - index,
    modified_ms: (30 - index) * 1000,
    size: 0,
    crash: false,
  }));
  expect(previousLog(files, "current.log")).toBe("previous.log");
  expect(previousLog(files, "previous.log")).toBe("old.log");
  expect(previousLog(files, "old.log")).toBeNull();
  expect(previousLog(files, null)).toBeNull();
  const previous = comparisonBaseline("Error at tick 12\n  at Alpha.Run() [0xabcdef]\n", MATCHER);
  const same = entries("Error at tick 99", "  at Alpha.Run() [0x123456]");
  expect(markNewEntries(same, previous)[0]?.isNew).toBe(false);
  const changed = entries("Error at tick 99", "  at Beta.Run() [0x123456]");
  expect(markNewEntries(changed, previous)[0]?.isNew).toBe(true);
});

test("expanded repeats show every original number with unique virtualization keys", () => {
  const grouped = groupEntries(
    entries("Error A", "  at Alpha.Run()", "Info", "Error A", "  at Beta.Run()"),
  );
  const expansion = { ...CLOSED, groups: new Set([1]), allTraces: true };
  const rows = entryRows(grouped, expansion);
  expect(rows.map((row) => row.number)).toEqual([1, 1, 2, 4, 5, 3]);
  expect(new Set(rows.map((row) => row.key)).size).toBe(rows.length);
  expect(exportText(exportEntries(grouped, expansion), false)).toBe(
    "Error A ×2\n  at Alpha.Run()\nInfo\n",
  );
});

test("export follows trace visibility and repeats appear once in grouped view", () => {
  const source = entries("Error A", "  at Alpha.Run()", "Error A", "  at Alpha.Run()");
  expect(exportText(exportEntries(source, CLOSED), false)).toBe("Error A\nError A\n");
  const grouped = groupEntries(source);
  expect(exportText(exportEntries(grouped, CLOSED), false)).toBe("Error A ×2\n");
  const open = { ...CLOSED, traces: new Set(["1:1"]) };
  expect(entryRows(grouped, open)).toHaveLength(2);
  expect(exportText(exportEntries(grouped, open), false)).toBe("Error A ×2\n  at Alpha.Run()\n");
  expect(entryRows(grouped, { ...open, allTraces: true })).toHaveLength(1);
});

test("large groups keep their occurrences out of the DOM until explicitly expanded", () => {
  const source = entries(...Array.from({ length: 10_000 }, () => "Error: repeated"));
  const grouped = groupEntries(source);
  expect(grouped[0]?.occurrences).toHaveLength(10_000);
  expect(entryRows(grouped, CLOSED)).toHaveLength(1);
});
