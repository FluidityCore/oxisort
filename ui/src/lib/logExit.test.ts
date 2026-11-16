import { expect, test } from "@playwright/test";

import { countLogErrors, updatedAfterLaunch } from "./logExit";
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
