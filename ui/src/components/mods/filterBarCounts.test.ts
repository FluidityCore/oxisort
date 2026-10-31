import { expect, test } from "@playwright/test";

import { countFilterIssues } from "./filterBarCounts";
import type { Issue } from "@/lib/types";

function issue(severity: Issue["severity"]): Issue {
  return { kind: "Incompatible", severity, mod_id: { game: "test", id: "mod" }, related: [] };
}

test("counts errors and warnings across mods", () => {
  expect(
    countFilterIssues({ first: [issue("Error"), issue("Warning")], second: [issue("Error")] }),
  ).toEqual({
    errors: 2,
    warnings: 1,
  });
});

test("returns zero counts for a list without issues", () => {
  expect(countFilterIssues({})).toEqual({ errors: 0, warnings: 0 });
});
