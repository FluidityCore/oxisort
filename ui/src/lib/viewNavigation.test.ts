import { expect, test } from "@playwright/test";

import { logEscapeAction } from "./viewNavigation";

test("Escape preserves overlays and clears a populated text field before leaving the log", () => {
  expect(logEscapeAction(true, true)).toBe("ignore");
  expect(logEscapeAction(false, true)).toBe("clear-field");
  expect(logEscapeAction(false, false)).toBe("return-to-mods");
});
