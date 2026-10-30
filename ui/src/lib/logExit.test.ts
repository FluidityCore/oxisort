import { expect, test } from "@playwright/test";

import { countLogErrors, updatedAfterLaunch } from "./logExit";

test("only a log modified after this launch qualifies for an exit notice", () => {
  const file = { name: "session.log", size: 200, modified: 100, modified_ms: 100_000 };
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
