import { expect, test } from "@playwright/test";

import { countLogErrors, exitLog, updatedAfterLaunch } from "./logExit";
import { compileRules } from "./logLines";

test("only a log modified after this launch qualifies for an exit notice", () => {
  const file = {
    name: "session.log",
    size: 200,
    modified: 100,
    modified_ms: 100_000,
    crash: false,
  };
  expect(updatedAfterLaunch(file, 99_500)).toBe(true);
  expect(updatedAfterLaunch(file, 100_000)).toBe(false);
  expect(updatedAfterLaunch(file, 101_000)).toBe(false);
  expect(updatedAfterLaunch({ ...file, modified_ms: 100_750 }, 100_500)).toBe(true);
});

test("exit errors count headers once, keeping exceptions and repeated errors", () => {
  expect(
    countLogErrors(
      "Exception: failed\n  at Library.Error()\nWarning\nError: again\nError: again\n",
    ),
  ).toBe(3);
  expect(countLogErrors("Ready\nWarning: missing file\n")).toBe(0);
});

test("exit errors follow the game's own levels when it has them", () => {
  const zomboid = compileRules({
    known_issues: [],
    key_conflicts: [],
    mod_problems: [],
    error_level: String.raw`^ERROR\s*:`,
    warning_level: String.raw`^WARN\s*:`,
  });
  const text = "LOG  : General f:0> fmod: result: No errors.\nERROR: General f:0 > broken\n";
  expect(countLogErrors(text)).toBe(2);
  expect(countLogErrors(text, zomboid)).toBe(1);
});

test("a crash report written since the launch wins over the newest log", () => {
  const log = (name: string, modified_ms: number, crash = false) => ({
    name,
    size: 1,
    modified: Math.floor(modified_ms / 1000),
    modified_ms,
    crash,
  });
  const files = [log("console.txt", 300_000), log("hs_err_pid9.log", 250_000, true)];
  expect(exitLog(files, 200_000)).toEqual({ name: "hs_err_pid9.log", crashed: true });
  expect(exitLog(files, 260_000)).toEqual({ name: "console.txt", crashed: false });
  expect(exitLog(files, 400_000)).toBeNull();
  expect(exitLog([log("hs_err_pid1.log", 100_000, true)], 200_000)).toBeNull();
});
