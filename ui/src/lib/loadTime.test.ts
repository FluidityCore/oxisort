import { expect, test } from "@playwright/test";

import { loadTimeLevel } from "./loadTime";

test("a load time is green under a second, orange from a second and red from five", () => {
  expect(loadTimeLevel(0)).toBe("fast");
  expect(loadTimeLevel(999)).toBe("fast");
  expect(loadTimeLevel(1000)).toBe("slow");
  expect(loadTimeLevel(4999)).toBe("slow");
  expect(loadTimeLevel(5000)).toBe("verySlow");
});
